//! Rewrites written text into how a person would read it aloud.
//!
//! Context decides the reading: "m" after a number is metres, "-" between
//! numbers is "to" in prose and "minus" in an equation, "1984" after "in" is a
//! year, "v1" is a variable. Every rule is deterministic and runs in
//! microseconds, so it costs nothing against time-to-first-word.

use crate::numbers::{cardinal, digits, ordinal, spoken_number, year};
use regex::{Captures, Regex};
use std::sync::LazyLock;

/// (symbol, singular, plural)
const UNITS: &[(&str, &str, &str)] = &[
    ("km/h", "kilometre per hour", "kilometres per hour"),
    ("mph", "mile per hour", "miles per hour"),
    ("kph", "kilometre per hour", "kilometres per hour"),
    ("rpm", "revolution per minute", "revolutions per minute"),
    ("fps", "frame per second", "frames per second"),
    ("kWh", "kilowatt hour", "kilowatt hours"),
    ("Wh", "watt hour", "watt hours"),
    ("km", "kilometre", "kilometres"),
    ("cm", "centimetre", "centimetres"),
    ("mm", "millimetre", "millimetres"),
    ("µm", "micrometre", "micrometres"),
    ("μm", "micrometre", "micrometres"),
    ("um", "micrometre", "micrometres"),
    ("nm", "nanometre", "nanometres"),
    ("m", "metre", "metres"),
    ("mi", "mile", "miles"),
    ("ft", "foot", "feet"),
    ("yd", "yard", "yards"),
    ("ms", "millisecond", "milliseconds"),
    ("µs", "microsecond", "microseconds"),
    ("μs", "microsecond", "microseconds"),
    ("ns", "nanosecond", "nanoseconds"),
    ("sec", "second", "seconds"),
    ("s", "second", "seconds"),
    ("min", "minute", "minutes"),
    ("hrs", "hour", "hours"),
    ("hr", "hour", "hours"),
    ("h", "hour", "hours"),
    ("kg", "kilogram", "kilograms"),
    ("mg", "milligram", "milligrams"),
    ("µg", "microgram", "micrograms"),
    ("g", "gram", "grams"),
    ("lbs", "pound", "pounds"),
    ("lb", "pound", "pounds"),
    ("oz", "ounce", "ounces"),
    ("mL", "millilitre", "millilitres"),
    ("ml", "millilitre", "millilitres"),
    ("L", "litre", "litres"),
    ("mmol", "millimole", "millimoles"),
    ("mol", "mole", "moles"),
    ("kN", "kilonewton", "kilonewtons"),
    ("N", "newton", "newtons"),
    ("kJ", "kilojoule", "kilojoules"),
    ("MJ", "megajoule", "megajoules"),
    ("J", "joule", "joules"),
    ("kcal", "kilocalorie", "kilocalories"),
    ("cal", "calorie", "calories"),
    ("GW", "gigawatt", "gigawatts"),
    ("MW", "megawatt", "megawatts"),
    ("kW", "kilowatt", "kilowatts"),
    ("mW", "milliwatt", "milliwatts"),
    ("W", "watt", "watts"),
    ("kV", "kilovolt", "kilovolts"),
    ("mV", "millivolt", "millivolts"),
    ("V", "volt", "volts"),
    ("mA", "milliamp", "milliamps"),
    ("kΩ", "kilohm", "kilohms"),
    ("MΩ", "megohm", "megohms"),
    ("Ω", "ohm", "ohms"),
    ("GHz", "gigahertz", "gigahertz"),
    ("MHz", "megahertz", "megahertz"),
    ("kHz", "kilohertz", "kilohertz"),
    ("Hz", "hertz", "hertz"),
    ("GPa", "gigapascal", "gigapascals"),
    ("MPa", "megapascal", "megapascals"),
    ("kPa", "kilopascal", "kilopascals"),
    ("Pa", "pascal", "pascals"),
    ("atm", "atmosphere", "atmospheres"),
    ("psi", "p s i", "p s i"),
    ("bar", "bar", "bar"),
    ("°C", "degree Celsius", "degrees Celsius"),
    ("°F", "degree Fahrenheit", "degrees Fahrenheit"),
    ("°", "degree", "degrees"),
    ("K", "kelvin", "kelvin"),
    ("rad", "radian", "radians"),
    ("dB", "decibel", "decibels"),
    ("TB", "terabyte", "terabytes"),
    ("GB", "gigabyte", "gigabytes"),
    ("MB", "megabyte", "megabytes"),
    ("KB", "kilobyte", "kilobytes"),
    ("kB", "kilobyte", "kilobytes"),
    ("Mbps", "megabit per second", "megabits per second"),
    ("Gbps", "gigabit per second", "gigabits per second"),
    ("px", "pixel", "pixels"),
    ("%", "percent", "percent"),
];

/// Units that need no space before them to count ("5A", "3x", "10k").
const TIGHT_ONLY: &[(&str, &str, &str)] = &[
    ("A", "amp", "amps"),
    ("x", "times", "times"),
    ("k", "thousand", "thousand"),
];

/// Units allowed in a compound like "m/s" even without a number in front.
const PER_UNITS: &[&str] = &["m", "km", "cm", "mm", "s", "h", "hr", "min", "kg", "g", "mol", "L", "mL", "N", "J", "W", "Pa", "K"];

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

fn unit(sym: &str) -> Option<(&'static str, &'static str)> {
    UNITS.iter().chain(TIGHT_ONLY).find(|u| u.0 == sym).map(|u| (u.1, u.2))
}

fn alternation(syms: impl Iterator<Item = &'static str>) -> String {
    let mut v: Vec<&str> = syms.collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    v.iter().map(|s| regex::escape(s)).collect::<Vec<_>>().join("|")
}

macro_rules! re {
    ($name:ident, $pat:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new(&$pat).expect(stringify!($name)));
    };
}

const NUM: &str = r"-?\d[\d,]*(?:\.\d+)?";
re!(URL, r"\bhttps?://(?:www\.)?([^\s/]+)(/[^\s]*)?|\bwww\.([^\s/]+)(/[^\s]*)?");
re!(EMAIL, r"\b([\w.+-]+)@([\w-]+(?:\.[\w-]+)+)\b");
re!(PHONE, r"(?:\+?1[-. ])?\(?\b(\d{3})\)?[-. ](\d{3})[-. ](\d{4})\b");
re!(VERSION, r"\b[vV]?(\d+(?:\.\d+){2,})\b");
re!(COEFF, r"\b(\d+)([a-z]{1,3})\b");
re!(DIVIDE, r"(\)|\w)\s+/\s+(\(|\w)");
re!(SCI_X, format!(r"({NUM})\s*(?:x|×|\*|times)\s*10\^\(?(-?\d+)\)?"));
re!(SCI_E, r"\b(\d(?:\.\d+)?)[eE]([+-]?\d+)\b");
re!(MONEY, r"([$€£¥])\s?(\d[\d,]*)(?:\.(\d{1,2}))?(?:\s?(thousand|million|billion|trillion|[kKMB]n?)\b)?");
re!(ISO_DATE, r"\b(\d{4})-(\d{2})-(\d{2})\b");
re!(SLASH_DATE, r"\b(\d{1,2})/(\d{1,2})/(\d{4})\b");
re!(TIME, r"\b(\d{1,2}):(\d{2})(?::\d{2})?\s?([aApP])\.?[mM]\b\.?|\b(\d{1,2}):(\d{2})\b");
re!(DECADE, r"\b(1[1-9]|20)?(\d)0'?s\b");
re!(ORDINAL, r"\b(\d+)(st|nd|rd|th)\b");
re!(WITH_UNIT, format!(
    r"(^|[^\p{{L}}\d.,])({NUM})(\s?)({u})(\^[23])?(?:/({u})(\^[23])?)?($|[^\p{{L}}\d])",
    u = alternation(UNITS.iter().chain(TIGHT_ONLY).map(|u| u.0))
));
re!(PER, format!(r"(^|[^\p{{L}}\d])({u})/({u})(\^[23])?($|[^\p{{L}}\d])", u = alternation(PER_UNITS.iter().copied())));
re!(FRACTION, r"(^|[^\w/.])(\d{1,3})/(\d{1,3})($|[^\w/])");
re!(RANGE, r"(\d)\s?[–—]\s?(-?\d)|(\d)-(\d)");
re!(VARIABLE, r"\b([A-Za-z])_?\{?(\d{1,2})\}?\b");
re!(POWER, r"\^\(?(-?[\w.]+)\)?");
re!(MINUS, r"(\w|\))\s+-\s+(\w|\()");
re!(NEGATIVE, r"(^|[\s(=+*/])-(\d|[A-Za-z]\b|\()");
re!(PLUS, r"(\w|\))\s*\+\s*(\w|\()");
re!(TIMES, r"(\w|\))\s*\*\s*(\w|\()");
re!(OVER, r"\b([A-Za-z]|\d+)\s*/\s*((?:delta |partial )?[A-Za-z]|\d+)\b");
re!(COMPARE, r"\s(<=|>=|!=|==|<|>)\s");
re!(YEAR_CONTEXT, format!(
    r"(?i)\b(in|since|from|until|till|by|of|year|during|before|after|circa|around|fy|q [1-4]|{})(,?\s+(?:\d{{1,2}},?\s+)?)(1[1-9]\d\d|20\d\d)\b",
    MONTHS.join("|")
));
re!(NUMBER, r"(^|[^\p{L}\d.,])(-?\d[\d,]*(?:\.\d+)?|\.\d+)");
re!(SPACES, r"[ \t]{2,}");

fn plural_of(num: &str) -> bool {
    let n = num.trim_start_matches(['-', '−']).replace(',', "");
    n != "1"
}

fn unit_phrase(num: &str, sym: &str, pow: Option<&str>, den: Option<&str>, den_pow: Option<&str>) -> Option<String> {
    let (sing, plur) = unit(sym)?;
    let base = if plural_of(num) { plur } else { sing };
    let mut s = match pow {
        Some("^2") => format!("square {base}"),
        Some("^3") => format!("cubic {base}"),
        _ => base.to_string(),
    };
    if let Some(d) = den {
        let (dsing, _) = unit(d)?;
        // keep "per" from doubling up on units that already say it
        s = s.replace(" per ", " ");
        s = match den_pow {
            Some("^2") if matches!(d, "s" | "sec" | "min" | "h" | "hr") => format!("{s} per {dsing} squared"),
            Some("^2") => format!("{s} per square {dsing}"),
            Some("^3") => format!("{s} per cubic {dsing}"),
            _ => format!("{s} per {dsing}"),
        };
    }
    Some(s)
}

fn money(c: &Captures) -> String {
    let (sing, plur) = match &c[1] {
        "$" => ("dollar", "dollars"),
        "€" => ("euro", "euros"),
        "£" => ("pound", "pounds"),
        _ => ("yen", "yen"),
    };
    let whole = c[2].replace(',', "");
    let scale = c.get(4).map(|m| match m.as_str().trim_end_matches('n') {
        "k" | "K" | "thousand" => "thousand",
        "M" | "million" => "million",
        "B" | "billion" => "billion",
        other => if other == "trillion" { "trillion" } else { "" },
    });
    if let Some(scale) = scale.filter(|s| !s.is_empty()) {
        let n = match c.get(3) {
            Some(f) => format!("{whole}.{}", f.as_str()),
            None => whole,
        };
        return format!("{} {scale} {plur}", spoken_number(&n));
    }
    let mut s = format!("{} {}", spoken_number(&whole), if whole == "1" { sing } else { plur });
    if let Some(cents) = c.get(3).map(|m| format!("{:0<2}", m.as_str())).and_then(|f| f.parse::<u64>().ok()).filter(|&n| n > 0) {
        let unit = if sing == "dollar" { if cents == 1 { "cent" } else { "cents" } } else { "" };
        s = if unit.is_empty() { format!("{s} {}", cardinal(cents)) } else { format!("{s} and {} {unit}", cardinal(cents)) };
    }
    s
}

fn date(y: &str, m: &str, d: &str) -> Option<String> {
    let (m, d) = (m.parse::<usize>().ok()?, d.parse::<u64>().ok()?);
    let month = MONTHS.get(m.checked_sub(1)?)?;
    let y = y.parse().ok()?;
    (1..=31).contains(&d).then(|| format!("{month} {}, {}", ordinal(d), year(y)))
}

fn time(h: &str, m: &str, ampm: Option<&str>) -> String {
    let hour = h.parse::<u64>().unwrap_or(0);
    let min = m.parse::<u64>().unwrap_or(0);
    let mut s = match min {
        0 if ampm.is_some() => cardinal(hour),
        0 => format!("{} o'clock", cardinal(hour)),
        1..=9 => format!("{} oh {}", cardinal(hour), cardinal(min)),
        _ => format!("{} {}", cardinal(hour), cardinal(min)),
    };
    if let Some(p) = ampm {
        s.push_str(if p.eq_ignore_ascii_case("a") { " a m" } else { " p m" });
    }
    s
}

fn fraction(n: u64, d: u64) -> String {
    match (n, d) {
        (1, 2) => "one half".into(),
        (_, 2) => format!("{} halves", cardinal(n)),
        (1, 4) => "one quarter".into(),
        (_, 4) => format!("{} quarters", cardinal(n)),
        (1, _) => format!("one {}", ordinal(d)),
        _ => format!("{} {}s", cardinal(n), ordinal(d)),
    }
}

/// Plain substitutions for symbols and abbreviations.
fn symbols(text: &str) -> String {
    const SUP: &[(char, &str)] = &[('²', "^2"), ('³', "^3"), ('¹', "^1"), ('⁰', "^0"), ('⁻', "^-")];
    const SUB: &str = "₀₁₂₃₄₅₆₇₈₉";
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        if let Some((_, r)) = SUP.iter().find(|(k, _)| *k == c) {
            s.push_str(r);
        } else if let Some(i) = SUB.chars().position(|k| k == c) {
            s.push(char::from(b'0' + i as u8));
        } else {
            s.push(c);
        }
    }
    // "^-" then a superscript digit: rejoin "^-^3" into "^-3"
    let s = s.replace("^-^", "^-").replace("−", "-");
    const WORDS: &[(&str, &str)] = &[
        ("≈", " approximately equals "), ("≤", " is less than or equal to "), ("≥", " is greater than or equal to "),
        ("≠", " is not equal to "), ("±", " plus or minus "), ("→", " goes to "), ("⇒", " implies "),
        ("∞", " infinity "), ("√", " square root of "), ("∑", " the sum of "), ("∫", " the integral of "),
        ("∂", " partial "), ("∆", " delta "), ("Δ", " delta "), ("δ", " delta "), ("π", " pi "), ("θ", " theta "),
        ("α", " alpha "), ("β", " beta "), ("γ", " gamma "), ("λ", " lambda "), ("σ", " sigma "), ("ω", " omega "),
        ("φ", " phi "), ("ρ", " rho "), ("τ", " tau "), ("ε", " epsilon "), ("η", " eta "), ("μ", " mu "),
        ("÷", " divided by "), ("×", " times "), ("·", " times "), ("&", " and "), ("…", "..."),
        ("e.g.", "for example"), ("i.e.", "that is"), ("etc.", "et cetera."), ("vs.", "versus"), (" vs ", " versus "),
        ("approx.", "approximately"), ("w/o", "without"), ("w/", "with "), ("Fig.", "Figure"), ("Eq.", "Equation"),
        ("Dr.", "Doctor"), ("Mr.", "Mister"), ("Mrs.", "Missus"), ("Prof.", "Professor"),
    ];
    let mut s = s;
    for (k, v) in WORDS {
        if s.contains(k) {
            s = s.replace(k, v);
        }
    }
    // µ/μ survive only inside units like µm; alone they are "mu"
    s
}

/// Rewrites `text` the way it should be spoken.
pub fn spoken(text: &str) -> String {
    let s = symbols(&crate::latex::expand(text));
    let s = URL.replace_all(&s, |c: &Captures| {
        let host = c.get(1).or(c.get(3)).map_or("", |m| m.as_str());
        let path = c.get(2).or(c.get(4)).map_or("", |m| m.as_str()).trim_end_matches('/');
        let mut out = host.replace('.', " dot ");
        if !path.is_empty() {
            out.push_str(&path.replace('/', " slash ").replace(['-', '_'], " "));
        }
        out
    });
    let s = EMAIL.replace_all(&s, |c: &Captures| format!("{} at {}", c[1].replace('.', " dot "), c[2].replace('.', " dot ")));
    let s = PHONE.replace_all(&s, |c: &Captures| format!("{}, {}, {}", digits(&c[1]), digits(&c[2]), digits(&c[3])));
    let s = VERSION.replace_all(&s, |c: &Captures| {
        c[1].split('.').map(spoken_number).collect::<Vec<_>>().join(" point ")
    });
    let s = SCI_X.replace_all(&s, |c: &Captures| format!("{} times ten to the {}", &c[1], &c[2]));
    let s = SCI_E.replace_all(&s, |c: &Captures| format!("{} times ten to the {}", &c[1], c[2].trim_start_matches('+')));
    let s = MONEY.replace_all(&s, money);
    let s = ISO_DATE.replace_all(&s, |c: &Captures| date(&c[1], &c[2], &c[3]).unwrap_or_else(|| c[0].to_string()));
    let s = SLASH_DATE.replace_all(&s, |c: &Captures| date(&c[3], &c[1], &c[2]).unwrap_or_else(|| c[0].to_string()));
    let s = {
        let src = s.as_ref();
        TIME.replace_all(src, |c: &Captures| match (c.get(1), c.get(4)) {
            (Some(h), _) => {
                // "p.m." can also end the sentence: keep the full stop when a new sentence follows
                let rest = src[c.get(0).unwrap().end()..].trim_start();
                let ends = c[0].ends_with('.') && rest.chars().next().is_none_or(|ch| ch.is_uppercase());
                format!("{}{}", time(h.as_str(), &c[2], c.get(3).map(|m| m.as_str())), if ends { "." } else { "" })
            }
            (None, Some(h)) if h.as_str().parse::<u32>().is_ok_and(|v| v < 24) && c[5].parse::<u32>().is_ok_and(|v| v < 60) => time(h.as_str(), &c[5], None),
            _ => c[0].to_string(),
        })
        .into_owned()
    };
    let s = DECADE.replace_all(&s, |c: &Captures| {
        let tens = c[2].parse::<u64>().unwrap_or(0) * 10;
        let word = match tens {
            0 => "hundreds".to_string(),
            t => { let w = cardinal(t); format!("{}ies", &w[..w.len() - 1]) }
        };
        match c.get(1) {
            Some(cent) if tens == 0 => format!("{} hundreds", cardinal(cent.as_str().parse().unwrap_or(0))),
            Some(cent) => format!("{} {word}", cardinal(cent.as_str().parse().unwrap_or(0))),
            None => word,
        }
    });
    let s = ORDINAL.replace_all(&s, |c: &Captures| c[1].parse::<u64>().map(ordinal).unwrap_or_else(|_| c[0].to_string()));
    let is_equation = s.contains('=');
    let s = WITH_UNIT.replace_all(&s, |c: &Captures| {
        let (sym, gap) = (&c[4], &c[3]);
        let tight = TIGHT_ONLY.iter().any(|u| u.0 == sym);
        // "5 A" or "a 3 x 3 grid" are not units; "5A" and "3x" are
        // in an equation "I = 2 A" is amps; in prose "5 A" is not a unit
        let spaced_amps = sym == "A" && is_equation;
        if (tight && !gap.is_empty() && !spaced_amps) || (sym == "K" && gap.is_empty()) {
            return c[0].to_string();
        }
        match unit_phrase(&c[2], sym, c.get(5).map(|m| m.as_str()), c.get(6).map(|m| m.as_str()), c.get(7).map(|m| m.as_str())) {
            Some(p) => format!("{}{} {p}{}", &c[1], spoken_number(&c[2]), &c[8]),
            None => c[0].to_string(),
        }
    });
    let s = PER.replace_all(&s, |c: &Captures| match unit_phrase("2", &c[2], None, Some(&c[3]), c.get(4).map(|m| m.as_str())) {
        Some(p) => format!("{}{p}{}", &c[1], &c[5]),
        None => c[0].to_string(),
    });
    let s = FRACTION.replace_all(&s, |c: &Captures| match (c[2].parse::<u64>(), c[3].parse::<u64>()) {
        (Ok(n), Ok(d)) if d > 1 && d <= 100 => format!("{}{}{}", &c[1], fraction(n, d), &c[4]),
        _ => c[0].to_string(),
    });
    let s = RANGE.replace_all(&s, |c: &Captures| match (c.get(1), c.get(3)) {
        (Some(a), _) => format!("{} to {}", a.as_str(), &c[2]),
        (None, Some(a)) if is_equation => format!("{} minus {}", a.as_str(), &c[4]),
        (None, Some(a)) => format!("{} to {}", a.as_str(), &c[4]),
        _ => c[0].to_string(),
    });
    let s = if is_equation {
        let s = COEFF.replace_all(&s, |c: &Captures| {
            let vars: Vec<String> = c[2].chars().map(String::from).collect();
            format!("{} {}", &c[1], vars.join(" "))
        });
        DIVIDE.replace_all(&s, "$1 over $2").into_owned()
    } else {
        s.into_owned()
    };
    let s = VARIABLE.replace_all(&s, |c: &Captures| format!("{} {}", &c[1], &c[2]));
    let s = POWER.replace_all(&s, |c: &Captures| match &c[1] {
        "2" => " squared".to_string(),
        "3" => " cubed".to_string(),
        p => format!(" to the power of {p}"),
    });
    let s = MINUS.replace_all(&s, "$1 minus $2");
    let s = NEGATIVE.replace_all(&s, "${1}minus ${2}");
    let s = PLUS.replace_all(&s, "$1 plus $2");
    let s = TIMES.replace_all(&s, "$1 times $2");
    let s = COMPARE.replace_all(&s, |c: &Captures| match &c[1] {
        "<=" => " is less than or equal to ",
        ">=" => " is greater than or equal to ",
        "!=" => " is not equal to ",
        "==" => " equals ",
        "<" => " is less than ",
        _ => " is greater than ",
    }.to_string());
    let s = s.replace(" = ", " equals ").replace('=', " equals ");
    // "A/B testing" is a name, not a ratio
    let s = OVER.replace_all(&s, |c: &Captures| {
        let caps = |t: &str| t.len() == 1 && t.chars().all(|ch| ch.is_ascii_uppercase());
        if caps(&c[1]) && caps(&c[2]) { format!("{} {}", &c[1], &c[2]) } else { format!("{} over {}", &c[1], &c[2]) }
    });
    let s = YEAR_CONTEXT.replace_all(&s, |c: &Captures| format!("{}{}{}", &c[1], &c[2], year(c[3].parse().unwrap_or(0))));
    let s = NUMBER.replace_all(&s, |c: &Captures| format!("{}{}", &c[1], spoken_number(&c[2])));
    let s = s.replace('#', " number ").replace('@', " at ").replace('~', " about ");
    SPACES.replace_all(s.trim(), " ").replace(" ,", ",").replace(" .", ".")
}

#[cfg(test)]
mod tests {
    use super::spoken;

    fn check(input: &str, want: &str) {
        assert_eq!(spoken(input), want, "input: {input}");
    }

    #[test]
    fn physics_with_units() {
        check("v1=1.53 m/s", "v one equals one point five three metres per second");
        check("a = 9.81 m/s²", "a equals nine point eight one metres per second squared");
        check("The block weighs 1 kg.", "The block weighs one kilogram.");
        check("ρ = 1000 kg/m^3", "rho equals one thousand kilograms per cubic metre");
        check("F = 12 N at 30°", "F equals twelve newtons at thirty degrees");
        check("It was 21.5°C outside", "It was twenty one point five degrees Celsius outside");
        check("A 5 kΩ resistor draws 2mA", "A five kilohms resistor draws two milliamps");
        check("Speed in km/h", "Speed in kilometres per hour");
    }

    #[test]
    fn units_need_a_number_or_a_compound() {
        check("I'm here", "I'm here");
        check("Plan A is fine", "Plan A is fine");
        check("a 3 x 3 grid", "a three x three grid");
        check("it's 3x faster", "it's three times faster");
    }

    #[test]
    fn maths() {
        check("x^2 + y^2 = r^2", "x squared plus y squared equals r squared");
        check("E = mc²", "E equals mc squared");
        check("x₀ ≈ 0.5", "x zero approximately equals zero point five");
        check("if a <= b", "if a is less than or equal to b");
        check("y = 5 - 3", "y equals five minus three");
        check("T = -40", "T equals minus forty");
        check("6.02 × 10^23", "six point zero two times ten to the twenty three");
        check("1.6e-19", "one point six times ten to the minus nineteen");
        check("Δx/Δt", "delta x over delta t");
    }

    #[test]
    fn latex_math() {
        check(r"$\sum^n_{i=1} i$", "the sum from i equals one to n of i");
        check(r"$\text{Energy} E=mc^2$", "Energy E equals m c squared");
        check("Use $x^2$ here.", "Use x squared here.");
        check(r"\(\frac{a}{b}\)", "a over b");
        check(r"\[\sqrt{x+1}\]", "square root of x plus one");
        check(r"$$\alpha_1 \leq \pi$$", "alpha sub one is less than or equal to pi");
        check(r"\frac{1}{2}", "one over two");
        check(r"$ \frac12 + \sqrt[3]{ 8 } $", "one over two plus cube root of eight");
        check(r"\begin{equation}\sum_{i=1}^{n} i\end{equation}", "the sum from i equals one to n of i");
        check(r"Pay $5 for $2x+1$.", "Pay five dollars for two x plus one.");
        check(r"$\frac{\sqrt{x}}{y^{3}}$", "square root of x over y cubed");
    }

    #[test]
    fn latex_keeps_prices_and_paths() {
        check("Pay $5 or $10.", "Pay five dollars or ten dollars.");
        let path = r"C:\Users\Alex\notes";
        check(path, path);
    }

    #[test]
    fn everyday_numbers() {
        check("It costs $5.20", "It costs five dollars and twenty cents");
        check("a $3M round", "a three million dollars round");
        check("Up 15% this year", "Up fifteen percent this year");
        check("pages 10-12", "pages ten to twelve");
        check("Meet at 3:45 pm.", "Meet at three forty five p m.");
        check("at 9 a.m. today, 10:30 a.m. tomorrow", "at nine a.m. today, ten thirty a m tomorrow");
        check("Due 2026-12-17", "Due December seventeenth, twenty twenty six");
        check("the 21st century", "the twenty first century");
        check("music of the 1980s", "music of the nineteen eighties");
        check("born in 1984", "born in nineteen eighty four");
        check("2048 tokens", "two thousand forty eight tokens");
        check("add 1/2 cup", "add one half cup");
        check("1,250 people", "one thousand two hundred fifty people");
    }

    #[test]
    fn codes_versions_and_equations() {
        check("Call 905-555-1234 now", "Call nine zero five, five five five, one two three four now");
        check("Version 2.0.1 shipped", "Version two point zero point one shipped");
        check("Q3 2025", "Q three twenty twenty five");
        check("x = (-b ± √(b^2 - 4ac)) / 2a", "x equals (minus b plus or minus square root of (b squared minus four a c)) over two a");
        check("where I = 2 A", "where I equals two amps");
        check("A/B tests", "A B tests");
    }

    #[test]
    fn abbreviations_links_and_symbols() {
        check("e.g. apples & pears", "for example apples and pears");
        check("See https://github.com/user/out-loud", "See github dot com slash user slash out loud");
        check("Email me at hi@example.com", "Email me at hi at example dot com");
        check("Dr. Smith, Fig. 3", "Doctor Smith, Figure three");
    }

    #[test]
    fn prose_is_left_alone() {
        let prose = "The quick brown fox jumps over the lazy dog, then rests.";
        check(prose, prose);
    }
}
