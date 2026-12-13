//! Numbers as words, so every voice reads them the same way.

const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const SCALES: [&str; 7] = ["", "thousand", "million", "billion", "trillion", "quadrillion", "quintillion"];

fn under_hundred(n: u64) -> String {
    if n < 20 {
        ONES[n as usize].to_string()
    } else if n % 10 == 0 {
        TENS[(n / 10) as usize].to_string()
    } else {
        format!("{} {}", TENS[(n / 10) as usize], ONES[(n % 10) as usize])
    }
}

fn under_thousand(n: u64) -> String {
    match (n / 100, n % 100) {
        (0, r) => under_hundred(r),
        (h, 0) => format!("{} hundred", ONES[h as usize]),
        (h, r) => format!("{} hundred {}", ONES[h as usize], under_hundred(r)),
    }
}

/// 1234 -> "one thousand two hundred thirty four".
pub fn cardinal(n: u64) -> String {
    if n == 0 {
        return "zero".into();
    }
    let mut parts = Vec::new();
    let mut rest = n;
    let mut scale = 0;
    while rest > 0 {
        let group = rest % 1000;
        if group > 0 {
            let words = under_thousand(group);
            parts.push(if scale > 0 { format!("{words} {}", SCALES[scale]) } else { words });
        }
        rest /= 1000;
        scale += 1;
    }
    parts.reverse();
    parts.join(" ")
}

/// "twenty one" -> "twenty first".
pub fn ordinal(n: u64) -> String {
    let words = cardinal(n);
    let (head, last) = match words.rsplit_once(' ') {
        Some((h, l)) => (format!("{h} "), l.to_string()),
        None => (String::new(), words.clone()),
    };
    let last = match last.as_str() {
        "one" => "first".into(),
        "two" => "second".into(),
        "three" => "third".into(),
        "five" => "fifth".into(),
        "eight" => "eighth".into(),
        "nine" => "ninth".into(),
        "twelve" => "twelfth".into(),
        l if l.ends_with('y') => format!("{}ieth", &l[..l.len() - 1]),
        l => format!("{l}th"),
    };
    format!("{head}{last}")
}

/// Years read in pairs: 1984 -> "nineteen eighty four", 2026 -> "twenty twenty six".
pub fn year(y: u64) -> String {
    match y {
        2000..=2009 => cardinal(y),
        1100..=2099 if y % 100 == 0 => format!("{} hundred", under_hundred(y / 100)),
        1100..=2099 if y % 100 < 10 => format!("{} oh {}", under_hundred(y / 100), ONES[(y % 100) as usize]),
        1100..=2099 => format!("{} {}", under_hundred(y / 100), under_hundred(y % 100)),
        _ => cardinal(y),
    }
}

pub fn digits(s: &str) -> String {
    s.chars().filter_map(|c| c.to_digit(10)).map(|d| ONES[d as usize]).collect::<Vec<_>>().join(" ")
}

/// Any written number: "-1,234.05" -> "negative one thousand two hundred thirty four point zero five".
/// Leading zeros and very long numbers are read digit by digit, like codes.
pub fn spoken_number(raw: &str) -> String {
    let (neg, body) = match raw.strip_prefix(['-', '−']) {
        Some(b) => (true, b),
        None => (false, raw),
    };
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i.replace(',', ""), Some(f)),
        None => (body.replace(',', ""), None),
    };
    let int_words = if int.is_empty() {
        "zero".to_string()
    } else if (int.len() > 1 && int.starts_with('0')) || int.len() > 18 {
        digits(&int)
    } else {
        int.parse::<u64>().map(cardinal).unwrap_or_else(|_| digits(&int))
    };
    let mut out = if neg { format!("negative {int_words}") } else { int_words };
    if let Some(f) = frac.filter(|f| !f.is_empty()) {
        out.push_str(" point ");
        out.push_str(&digits(f));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinals() {
        assert_eq!(cardinal(0), "zero");
        assert_eq!(cardinal(42), "forty two");
        assert_eq!(cardinal(100), "one hundred");
        assert_eq!(cardinal(1_234), "one thousand two hundred thirty four");
        assert_eq!(cardinal(3_000_017), "three million seventeen");
    }

    #[test]
    fn ordinals() {
        assert_eq!(ordinal(1), "first");
        assert_eq!(ordinal(12), "twelfth");
        assert_eq!(ordinal(21), "twenty first");
        assert_eq!(ordinal(40), "fortieth");
        assert_eq!(ordinal(103), "one hundred third");
    }

    #[test]
    fn years() {
        assert_eq!(year(1984), "nineteen eighty four");
        assert_eq!(year(2026), "twenty twenty six");
        assert_eq!(year(2005), "two thousand five");
        assert_eq!(year(1900), "nineteen hundred");
        assert_eq!(year(1905), "nineteen oh five");
    }

    #[test]
    fn written_numbers() {
        assert_eq!(spoken_number("1.53"), "one point five three");
        assert_eq!(spoken_number("-2"), "negative two");
        assert_eq!(spoken_number("1,000,000"), "one million");
        assert_eq!(spoken_number("007"), "zero zero seven");
        assert_eq!(spoken_number(".5"), "zero point five");
    }
}
