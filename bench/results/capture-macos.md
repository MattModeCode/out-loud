# Selection capture on macOS

Measured 2026-12-13 on macOS 27.2 (M5 Pro), debug build. Each app had the same
79-character sentence selected with Cmd+A, then the shortcut was pressed.

| App | Method | Time | Result |
|---|---|---|---|
| TextEdit | Accessibility | 24 ms | full text |
| Preview (PDF) | Accessibility | 30 ms | full text |
| Safari | Clipboard fallback | 67 ms | full text |
| VS Code (Electron) | Clipboard on first read, Accessibility (5 ms) after | 55 ms | full text |
| Microsoft Word | Clipboard fallback | 45-63 ms | full text |
| Google Chrome | Accessibility | 0.5 ms | address-bar selection read; page-content selection not verified (test window stayed on another Space) |
| Notes | not tested | | skipped to avoid reading private notes |

Clipboard fallback check: a marker string was on the clipboard before the Word
read and was still there, unchanged, after it. The byte-for-byte restore of
every pasteboard item and type is covered by `snapshot_restore_is_byte_identical`.
