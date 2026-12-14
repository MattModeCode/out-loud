mod capture;
mod settings;

use outloud_engine::{
    reader::{Event, Reader, SpeakRequest},
    voices::{self, VOICES},
};
use settings::Settings;
use std::{
    io::Write,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, RunEvent, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const OVERLAY: &str = "overlay";
const MAIN: &str = "main";
const OVERLAY_W: f64 = 620.0;
const OVERLAY_H: f64 = 150.0;
/// Gap between the overlay and the bottom of the screen's usable area.
const OVERLAY_MARGIN: f64 = 72.0;
/// Time the overlay's exit animation needs before the window is hidden.
const OVERLAY_EXIT: Duration = Duration::from_millis(700);
/// Timing log lines kept on disk, so it can never grow without bound.
const MAX_TIMING_LINES: usize = 2000;

struct AppState {
    reader: Reader,
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    timings_path: PathBuf,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UiState {
    settings: Settings,
    voices: &'static [voices::Voice],
    trusted: bool,
    platform: &'static str,
    version: &'static str,
    /// Set by OUTLOUD_BENCH: windows report frame timings for the benchmark.
    bench: bool,
}

fn platform() -> &'static str {
    if cfg!(target_os = "macos") { "macos" } else if cfg!(windows) { "windows" } else { "linux" }
}

fn state(app: &AppHandle) -> tauri::State<'_, AppState> {
    app.state::<AppState>()
}

fn models_dir(app: &AppHandle) -> PathBuf {
    if let Ok(p) = std::env::var("OUTLOUD_MODELS") {
        return PathBuf::from(p);
    }
    let bundled = app.path().resource_dir().map(|d| d.join("models")).unwrap_or_default();
    if bundled.is_dir() {
        return bundled;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models")
}

fn append_timing(path: &PathBuf, line: serde_json::Value) {
    let keep = std::fs::read_to_string(path)
        .map(|s| s.lines().rev().take(MAX_TIMING_LINES - 1).collect::<Vec<_>>().into_iter().rev().map(str::to_owned).collect::<Vec<_>>())
        .unwrap_or_default();
    if let Ok(mut f) = std::fs::File::create(path) {
        for l in keep {
            let _ = writeln!(f, "{l}");
        }
        let _ = writeln!(f, "{line}");
    }
}

/// Places the overlay at the bottom centre of the screen the pointer is on.
fn place_overlay(app: &AppHandle) {
    let Some(w) = app.get_webview_window(OVERLAY) else { return };
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let area = m.work_area();
        let x = area.position.x as f64 + (area.size.width as f64 - OVERLAY_W * scale) / 2.0;
        let y = area.position.y as f64 + area.size.height as f64 - (OVERLAY_H + OVERLAY_MARGIN) * scale;
        let _ = w.set_position(PhysicalPosition::new(x as i32, y as i32));
    }
}

fn show_overlay(app: &AppHandle) {
    if !state(app).settings.lock().unwrap().show_overlay {
        return;
    }
    place_overlay(app);
    if let Some(w) = app.get_webview_window(OVERLAY) {
        let _ = w.show();
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn on_reader_event(app: &AppHandle, event: Event) {
    match &event {
        Event::Started { .. } => show_overlay(app),
        Event::Timing { generation, capture_ms, device_ms, synth_ms, first_audio_ms, chunk_words } => {
            let st = state(app);
            let voice = st.settings.lock().unwrap().voice.clone();
            append_timing(&st.timings_path, serde_json::json!({
                "generation": generation, "voice": voice, "captureMs": capture_ms, "deviceMs": device_ms,
                "synthMs": synth_ms, "firstAudioMs": first_audio_ms, "chunkWords": chunk_words,
            }));
        }
        Event::Finished { .. } => {
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(OVERLAY_EXIT);
                let st = state(&app);
                if !st.reader.is_speaking() && !st.reader.is_rendering() {
                    if let Some(w) = app.get_webview_window(OVERLAY) {
                        let _ = w.hide();
                    }
                }
            });
        }
        _ => {}
    }
    let _ = app.emit("reader", &event);
}

fn notice(app: &AppHandle, message: &str) {
    show_overlay(app);
    let _ = app.emit("notice", message);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2200));
        if !state(&app).reader.is_speaking() {
            if let Some(w) = app.get_webview_window(OVERLAY) {
                let _ = w.hide();
            }
        }
    });
}

/// The hotkey: read the selection, or stop if already reading.
fn on_hotkey(app: &AppHandle, pressed: Instant) {
    let st = state(app);
    if st.reader.is_speaking() || st.reader.is_rendering() {
        st.reader.stop();
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let t = Instant::now();
        let selection = capture::selection();
        let capture_ms = t.elapsed().as_secs_f32() * 1000.0;
        if cfg!(debug_assertions) {
            eprintln!("[capture] {:?} in {capture_ms:.1} ms", selection.as_ref().map(|(t, m)| (m, t.chars().count(), t.chars().take(90).collect::<String>())));
        }
        let st = state(&app);
        match selection {
            Some((text, method)) => {
                let (voice_id, speed) = {
                    let s = st.settings.lock().unwrap();
                    (s.voice.clone(), s.speed)
                };
                let _ = app.emit("capture", serde_json::json!({ "method": method, "chars": text.chars().count(), "captureMs": capture_ms }));
                st.reader.speak(SpeakRequest { text, voice_id, speed, trigger: pressed, capture_ms });
            }
            None if !capture::is_trusted() => {
                notice(&app, "Out loud needs Accessibility access to read selections.");
                capture::request_trust();
            }
            None => notice(&app, "Highlight some text first, then press the shortcut."),
        }
    });
}

fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let shortcut: Shortcut = hotkey.parse().map_err(|e| format!("Shortcut not recognised: {e}"))?;
    let gs = app.global_shortcut();
    gs.unregister_all().map_err(|e| e.to_string())?;
    gs.register(shortcut).map_err(|e| format!("That shortcut is taken by another app ({e})"))
}

#[tauri::command]
fn get_state(app: AppHandle) -> UiState {
    UiState {
        settings: state(&app).settings.lock().unwrap().clone(),
        voices: VOICES,
        trusted: capture::is_trusted(),
        platform: platform(),
        version: env!("CARGO_PKG_VERSION"),
        bench: std::env::var_os("OUTLOUD_BENCH").is_some(),
    }
}

#[tauri::command]
fn update_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    let st = state(&app);
    let next = settings.sanitized();
    let prev = st.settings.lock().unwrap().clone();
    if next.hotkey != prev.hotkey {
        if let Err(e) = register_hotkey(&app, &next.hotkey) {
            let _ = register_hotkey(&app, &prev.hotkey);
            return Err(e);
        }
    }
    if let Some(v) = voices::find(&next.voice) {
        st.reader.warm(v.model);
    }
    next.save(&st.settings_path).map_err(|e| format!("Could not save settings: {e}"))?;
    *st.settings.lock().unwrap() = next.clone();
    let _ = app.emit("settings", &next);
    Ok(next)
}

#[tauri::command]
fn speak(app: AppHandle, text: String) -> u64 {
    let st = state(&app);
    let (voice_id, speed) = {
        let s = st.settings.lock().unwrap();
        (s.voice.clone(), s.speed)
    };
    st.reader.speak(SpeakRequest { text, voice_id, speed, trigger: Instant::now(), capture_ms: 0.0 })
}

#[tauri::command]
fn preview_voice(app: AppHandle, voice_id: String) -> Result<u64, String> {
    let v = voices::find(&voice_id).ok_or("Unknown voice")?;
    let st = state(&app);
    let speed = st.settings.lock().unwrap().speed;
    let text = format!("Hi, I'm {}. Highlight any text and I'll read it out loud.", v.name);
    Ok(st.reader.speak(SpeakRequest { text, voice_id, speed, trigger: Instant::now(), capture_ms: 0.0 }))
}

#[tauri::command]
fn stop(app: AppHandle) {
    state(&app).reader.stop();
}

#[tauri::command]
fn toggle_pause(app: AppHandle) {
    state(&app).reader.toggle_pause();
}

#[tauri::command]
fn request_accessibility() -> bool {
    capture::request_trust()
}

#[tauri::command]
fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

#[tauri::command]
fn recent_timings(app: AppHandle) -> Vec<serde_json::Value> {
    std::fs::read_to_string(&state(&app).timings_path)
        .unwrap_or_default()
        .lines()
        .rev()
        .take(50)
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Frame-time report from a window, for the benchmark (dev builds only log it).
#[tauri::command]
fn report_frames(app: AppHandle, window: String, stats: serde_json::Value) {
    let path = state(&app).timings_path.with_file_name("frames.jsonl");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", serde_json::json!({ "window": window, "stats": stats }));
    }
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let read = MenuItem::with_id(app, "read", "Read selection", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause or resume", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Stop", true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open Out loud", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Out loud", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&read, &pause, &stop, &sep, &open, &quit])?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    TrayIconBuilder::with_id("tray")
        .icon_templated(icon)
        .tooltip("Out loud")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, e| match e.id.as_ref() {
            // give the menu time to close so the user's app is frontmost again
            "read" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(180));
                    on_hotkey(&app, Instant::now());
                });
            }
            "pause" => state(app).reader.toggle_pause(),
            "stop" => state(app).reader.stop(),
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = e {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn build_overlay(app: &tauri::App) -> tauri::Result<()> {
    let w = WebviewWindowBuilder::new(app, OVERLAY, WebviewUrl::App("overlay".into()))
        .title("Out loud")
        .inner_size(OVERLAY_W, OVERLAY_H)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .visible(false)
        .build()?;
    let _ = w.set_ignore_cursor_events(false);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// A chunk render cannot be interrupted; quitting waits this long for it.
const EXIT_RENDER_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        on_hotkey(app, Instant::now());
                    }
                })
                .build(),
        )
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let config_dir = app.path().app_config_dir()?;
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let settings_path = config_dir.join("settings.json");
            let settings = Settings::load(&settings_path);
            let handle = app.handle().clone();
            let reader = Reader::spawn(models_dir(&handle), std::sync::Arc::new(move |e| on_reader_event(&handle, e)));
            if let Some(v) = voices::find(&settings.voice) {
                reader.warm(v.model);
            }
            let hotkey = settings.hotkey.clone();
            let first_run = !settings.onboarded;
            app.manage(AppState { reader, settings: Mutex::new(settings), settings_path, timings_path: data_dir.join("timings.jsonl") });
            if let Err(e) = register_hotkey(app.handle(), &hotkey) {
                eprintln!("hotkey: {e}");
            }
            build_tray(app)?;
            build_overlay(app)?;
            if first_run || std::env::var_os("OUTLOUD_SHOW").is_some() {
                show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == MAIN {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_state, update_settings, speak, preview_voice, stop, toggle_pause,
            request_accessibility, open_accessibility_settings, recent_timings, report_frames
        ])
        .build(tauri::generate_context!())
        .expect("error while building Out loud");
    app.run(|app, event| match event {
        // a menu bar app keeps running with no windows open
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => app.state::<AppState>().reader.shutdown(EXIT_RENDER_WAIT),
        // opening the app again from the Dock, Finder or Spotlight while it runs in the menu bar
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_main(app),
        _ => {}
    });
}
