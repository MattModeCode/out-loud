//! Read common LaTeX selections without interpreting arbitrary TeX macros.
use crate::numbers::spoken_number;
use regex::Regex;
use std::{borrow::Cow, sync::LazyLock};

static START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[A-Za-z]:\\\S*|\\begin\{(?:equation|align|gather)\*?\}|\\[(\[]|\$\$?|\\[a-zA-Z]+|[_^]\{",
    )
    .unwrap()
});

pub fn expand(text: &str) -> Cow<'_, str> {
    if !text.contains(['\\', '$', '^', '_']) {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut copied = 0;
    let mut pos = 0;
    while let Some(m) = START.find_at(text, pos) {
        pos = m.end();
        let tail = &text[pos..];
        let token = m.as_str();
        let close = match token {
            // Skip Windows paths, including directories named after commands.
            t if t.as_bytes().get(1) == Some(&b':') => continue,
            "$" | "$$" => token.to_owned(),
            r"\(" => r"\)".into(),
            r"\[" => r"\]".into(),
            t if t.starts_with(r"\begin") => t.replace("begin", "end"),
            _ => String::new(),
        };
        let words = if !close.is_empty() {
            let Some((body, rest)) = tail.split_once(&close) else {
                continue;
            };
            // A price followed by another price or an inline equation.
            if token == "$"
                && (body.is_empty()
                    || (body.ends_with(char::is_whitespace)
                        && !body.starts_with(char::is_whitespace))
                    || rest.starts_with(|c: char| c.is_ascii_digit()))
            {
                continue;
            }
            pos = text.len() - rest.len();
            Reader(body).sequence(None, 0)
        } else {
            if token.starts_with('\\') && !known(&token[1..].to_ascii_lowercase()) {
                continue;
            }
            let mut reader = Reader(&text[m.start()..]);
            let mut words = reader.atom(0);
            while reader.0.starts_with(['^', '_']) {
                words.push(' ');
                words.push_str(&reader.atom(0));
            }
            pos = text.len() - reader.0.len();
            words
        };
        out.push_str(&text[copied..m.start()]);
        out.push(' ');
        out.push_str(&words);
        out.push(' ');
        copied = pos;
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

fn known(name: &str) -> bool {
    matches!(
        name,
        "frac"
            | "dfrac"
            | "tfrac"
            | "sqrt"
            | "sum"
            | "prod"
            | "int"
            | "lim"
            | "text"
            | "mathrm"
            | "mathbf"
            | "mathit"
            | "textbf"
            | "emph"
            | "section"
            | "operatorname"
    ) || symbol(name).is_some()
}

fn symbol(name: &str) -> Option<&str> {
    Some(match name {
        "alpha" | "beta" | "gamma" | "delta" | "epsilon" | "zeta" | "eta" | "theta" | "iota"
        | "kappa" | "lambda" | "mu" | "nu" | "xi" | "omicron" | "pi" | "rho" | "sigma" | "tau"
        | "upsilon" | "phi" | "chi" | "psi" | "omega" | "partial" | "min" | "max" | "log" => name,
        "times" | "cdot" => "times",
        "div" => "divided by",
        "pm" => "plus or minus",
        "le" | "leq" => "is less than or equal to",
        "ge" | "geq" => "is greater than or equal to",
        "ne" | "neq" => "is not equal to",
        "approx" => "approximately equals",
        "infty" => "infinity",
        "to" | "rightarrow" => "goes to",
        "sin" => "sine",
        "cos" => "cosine",
        "tan" => "tangent",
        "ln" => "natural log",
        "left" | "right" | "quad" | "qquad" | "displaystyle" => "",
        _ => return None,
    })
}

struct Reader<'a>(&'a str);

impl<'a> Reader<'a> {
    fn take(&mut self, pred: impl Fn(char) -> bool) -> &'a str {
        let src = self.0;
        self.0 = src.trim_start_matches(pred);
        &src[..src.len() - self.0.len()]
    }

    fn sequence(&mut self, end: Option<char>, depth: usize) -> String {
        let mut words = Vec::new();
        while !self.0.is_empty() {
            self.0 = self.0.trim_start();
            if let Some(rest) = end.and_then(|c| self.0.strip_prefix(c)) {
                self.0 = rest;
                break;
            }
            let word = self.atom(depth);
            if !word.is_empty() {
                words.push(word);
            }
        }
        words.join(" ")
    }

    // TeX arguments without braces consume a single token, as in \frac12.
    fn argument(&mut self, depth: usize) -> String {
        self.0 = self.0.trim_start();
        match self.0.as_bytes().first() {
            Some(b'0'..=b'9') => {
                let (digit, rest) = self.0.split_at(1);
                self.0 = rest;
                spoken_number(digit)
            }
            Some(b'a'..=b'z' | b'A'..=b'Z') => {
                let (letter, rest) = self.0.split_at(1);
                self.0 = rest;
                letter.into()
            }
            _ => self.atom(depth),
        }
    }

    fn atom(&mut self, depth: usize) -> String {
        self.0 = self.0.trim_start();
        let Some(c) = self.0.chars().next() else {
            return String::new();
        };
        // Bound recursion even on malformed selections.
        if depth >= 48 {
            return std::mem::take(&mut self.0).to_owned();
        }
        if c.is_ascii_digit() {
            let src = self.0;
            self.take(|c| c.is_ascii_digit());
            if self
                .0
                .strip_prefix('.')
                .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
            {
                self.0 = &self.0[1..];
                self.take(|c| c.is_ascii_digit());
            }
            return spoken_number(&src[..src.len() - self.0.len()]);
        }
        if c.is_ascii_alphabetic() {
            let letters = self.take(|c| c.is_ascii_alphabetic());
            return letters
                .chars()
                .map(String::from)
                .collect::<Vec<_>>()
                .join(" ");
        }
        self.0 = &self.0[c.len_utf8()..];
        let next = depth + 1;
        match c {
            '{' => self.sequence(Some('}'), next),
            '^' => match self.argument(next).as_str() {
                "two" => "squared".into(),
                "three" => "cubed".into(),
                power => format!("to the power of {power}"),
            },
            '_' => format!("sub {}", self.argument(next)),
            '+' => "plus".into(),
            '-' => "minus".into(),
            '=' => "equals".into(),
            '/' => "over".into(),
            '*' => "times".into(),
            '<' => "is less than".into(),
            '>' => "is greater than".into(),
            '&' | '}' | '~' => String::new(),
            '\\' => {
                let name = self.take(|c| c.is_ascii_alphabetic());
                match name {
                    "" => {
                        let Some(ch) = self.0.chars().next() else {
                            return String::new();
                        };
                        self.0 = &self.0[ch.len_utf8()..];
                        match ch {
                            '\\' => ",".into(),
                            '%' => "percent".into(),
                            _ => String::new(),
                        }
                    }
                    "text" | "textbf" | "emph" | "section" | "mathrm" | "operatorname" => {
                        if let Some((content, rest)) = self
                            .0
                            .trim_start()
                            .strip_prefix('{')
                            .and_then(|s| s.split_once('}'))
                        {
                            if !content.contains('{') {
                                self.0 = rest;
                                return content.into();
                            }
                        }
                        self.argument(next)
                    }
                    "frac" | "dfrac" | "tfrac" => {
                        format!("{} over {}", self.argument(next), self.argument(next))
                    }
                    "sqrt" => {
                        let root = if let Some(rest) = self.0.strip_prefix('[') {
                            self.0 = rest;
                            match self.sequence(Some(']'), next).as_str() {
                                "three" => "cube".into(),
                                n => format!("index {n}"),
                            }
                        } else {
                            "square".into()
                        };
                        format!("{root} root of {}", self.argument(next))
                    }
                    "sum" | "prod" | "int" | "lim" => {
                        let op = match name {
                            "sum" => "sum",
                            "prod" => "product",
                            "int" => "integral",
                            _ => "limit",
                        };
                        let mut lower = None;
                        let mut upper = None;
                        for _ in 0..2 {
                            let bounds = self.0.trim_start();
                            let slot = match bounds.as_bytes().first() {
                                Some(b'_') => &mut lower,
                                Some(b'^') => &mut upper,
                                _ => break,
                            };
                            self.0 = &bounds[1..];
                            *slot = Some(self.argument(next));
                        }
                        let mut phrase = format!("the {op}");
                        if let Some(value) = lower {
                            let relation = if name == "lim" { "as" } else { "from" };
                            phrase.push_str(&format!(" {relation} {value}"));
                        }
                        if let Some(value) = upper {
                            phrase.push_str(&format!(" to {value}"));
                        }
                        format!("{phrase} of")
                    }
                    _ => {
                        let lower = name.to_ascii_lowercase();
                        if let Some(word) = symbol(&lower) {
                            word.into()
                        } else if known(name) {
                            self.argument(next)
                        } else {
                            name.into()
                        }
                    }
                }
            }
            _ => c.into(),
        }
    }
}
