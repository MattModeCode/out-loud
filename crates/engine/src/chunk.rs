//! Turns a raw selection into speakable chunks.
//!
//! The first chunk is deliberately short so the model can render it in a
//! fraction of the time a whole sentence takes: time-to-first-audio scales
//! with chunk length. Later chunks are whole sentences, rendered while the
//! earlier ones play, so prosody stays natural after the opening words.

/// Words in the opening chunk when no early punctuation gives a natural break.
const FIRST_CHUNK_WORDS: usize = 3;
/// Latest word index at which an early comma or function word may end the opening chunk.
const FIRST_CHUNK_MAX_WORDS: usize = 4;
/// Sentences longer than this are split at clause punctuation.
const MAX_CHUNK_WORDS: usize = 28;

const FUNCTION_WORDS: &[&str] = &[
    "the", "a", "an", "to", "of", "and", "or", "but", "that", "which", "in", "on", "for",
    "with", "at", "by", "from", "as", "is", "are", "was", "were", "you", "it", "this",
    "when", "while", "because", "so", "if", "then",
];

/// Cleans text pulled off a screen: rejoins words hyphenated across line
/// breaks, drops soft hyphens and zero-width characters, collapses whitespace
/// but keeps paragraph breaks as sentence ends.
pub fn normalize(raw: &str) -> String {
    let mut text = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // "exam-\nple" -> "example"
        if c == '-' && i > 0 && chars[i - 1].is_alphabetic() {
            let mut j = i + 1;
            while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t' || chars[j] == '\r') {
                j += 1;
            }
            if j < chars.len() && chars[j] == '\n' {
                let mut k = j + 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                if k < chars.len() && chars[k].is_lowercase() {
                    i = k;
                    continue;
                }
            }
        }
        match c {
            '\u{00AD}' | '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' => {}
            _ => text.push(c),
        }
        i += 1;
    }

    let mut out = String::with_capacity(text.len());
    for (n, para) in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).enumerate() {
        if n > 0 {
            let ends_sentence = out.ends_with(['.', '!', '?', ':', ';', '…']);
            out.push_str(if ends_sentence { " " } else { ". " });
        }
        let mut first = true;
        for word in para.split_whitespace() {
            if !first {
                out.push(' ');
            }
            out.push_str(word);
            first = false;
        }
    }
    out
}

/// Splits normalized text into sentences, keeping terminal punctuation.
fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        current.push(c);
        let is_terminal = matches!(c, '.' | '!' | '?' | '…');
        let next = chars.get(i + 1).copied();
        let at_boundary = match next {
            None => true,
            Some(n) => n == ' ' || n == '"' || n == '\u{201D}' || n == ')',
        };
        if is_terminal && at_boundary && !is_abbreviation(&current) {
            // pull a closing quote or bracket onto this sentence
            push_trimmed(&mut out, &current);
            current.clear();
        }
    }
    push_trimmed(&mut out, &current);
    out
}

fn push_trimmed(out: &mut Vec<String>, s: &str) {
    let t = s.trim().trim_start_matches(['"', '\u{201D}', ')']).trim();
    if t.chars().any(char::is_alphanumeric) {
        out.push(t.to_string());
    } else if let Some(last) = out.last_mut() {
        last.push_str(t);
    }
}

fn is_abbreviation(sentence: &str) -> bool {
    let last = sentence.split_whitespace().last().unwrap_or("");
    let word = last.trim_end_matches('.').to_ascii_lowercase();
    matches!(
        word.as_str(),
        "mr" | "mrs" | "ms" | "dr" | "prof" | "sr" | "jr" | "st" | "vs" | "etc" | "e.g" | "i.e"
            | "fig" | "no" | "approx" | "inc" | "ltd" | "co"
    ) || (word.len() == 1 && word.chars().all(|c| c.is_ascii_alphabetic()))
        // "p.m." / "a.m." style dotted abbreviations
        || (word.contains('.') && word.len() <= 4)
}

/// Index (in words) where the opening chunk should end.
fn first_cut(words: &[&str]) -> usize {
    if words.len() <= FIRST_CHUNK_WORDS {
        return words.len();
    }
    // a clause mark in the first few words is the most natural break
    for (i, w) in words.iter().enumerate().take(FIRST_CHUNK_MAX_WORDS) {
        if w.ends_with([',', ';', ':']) || w.ends_with('\u{2014}') {
            return i + 1;
        }
    }
    // otherwise break before a function word, so the opening phrase is whole
    for (i, w) in words.iter().enumerate().take(FIRST_CHUNK_MAX_WORDS).skip(2) {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric()).to_ascii_lowercase();
        if FUNCTION_WORDS.contains(&bare.as_str()) {
            return i;
        }
    }
    FIRST_CHUNK_WORDS
}

/// Splits an overlong sentence at clause punctuation nearest its middle.
fn split_long(sentence: &str) -> Vec<String> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    if words.len() <= MAX_CHUNK_WORDS {
        return vec![sentence.to_string()];
    }
    let mid = words.len() / 2;
    let cut = (1..words.len() - 1)
        .filter(|&i| words[i - 1].ends_with([',', ';', ':']))
        .min_by_key(|&i| i.abs_diff(mid))
        .unwrap_or(mid);
    let mut out = split_long(&words[..cut].join(" "));
    out.extend(split_long(&words[cut..].join(" ")));
    out
}

/// Normalizes `raw` and returns the chunks to synthesize, in order.
pub fn chunks(raw: &str) -> Vec<String> {
    let text = crate::spoken::spoken(&normalize(raw));
    let mut sents = sentences(&text).into_iter();
    let Some(first) = sents.next() else { return Vec::new() };
    let words: Vec<&str> = first.split_whitespace().collect();
    let cut = first_cut(&words);
    let mut out = vec![words[..cut].join(" ")];
    if cut < words.len() {
        out.extend(split_long(&words[cut..].join(" ")));
    }
    for s in sents {
        out.extend(split_long(&s));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejoins_line_break_hyphenation_and_keeps_real_hyphens() {
        assert_eq!(normalize("an exam-\nple of well-known text"), "an example of well-known text");
        assert_eq!(normalize("Hyphen-\n  Capital"), "Hyphen- Capital");
    }

    #[test]
    fn paragraph_breaks_become_sentence_ends() {
        assert_eq!(normalize("Title\n\nBody text here."), "Title. Body text here.");
        assert_eq!(normalize("One.\n\nTwo"), "One. Two");
    }

    #[test]
    fn strips_invisible_characters() {
        assert_eq!(normalize("in\u{00AD}vis\u{200B}ible"), "invisible");
    }

    #[test]
    fn first_chunk_is_short_and_breaks_at_a_comma() {
        let c = chunks("However, the committee decided to postpone the vote until next week.");
        assert_eq!(c[0], "However,");
        assert_eq!(c[1], "the committee decided to postpone the vote until next week.");
    }

    #[test]
    fn first_chunk_breaks_before_a_function_word() {
        let c = chunks("Out loud reads the text you select the moment you press the shortcut.");
        assert_eq!(c[0], "Out loud reads");
        assert!(c[0].split_whitespace().count() <= FIRST_CHUNK_MAX_WORDS);
    }

    #[test]
    fn short_first_sentence_stays_whole() {
        let c = chunks("Hello there. This is the second sentence.");
        assert_eq!(c, vec!["Hello there.", "This is the second sentence."]);
    }

    #[test]
    fn abbreviations_do_not_end_sentences() {
        let c = chunks("Hi. Dr. Smith met Mr. Jones at noon today. Then they left.");
        assert_eq!(c, vec!["Hi.", "Doctor Smith met Mister Jones at noon today.", "Then they left."]);
    }

    #[test]
    fn long_sentences_split_at_clauses() {
        let long = (0..30).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ")
            + ", "
            + &(0..30).map(|i| format!("x{i}")).collect::<Vec<_>>().join(" ")
            + ".";
        let c = chunks(&format!("Start. {long}"));
        assert!(c.iter().all(|s| s.split_whitespace().count() <= MAX_CHUNK_WORDS), "{c:?}");
        assert!(c.len() >= 3, "{c:?}");
    }

    #[test]
    fn every_word_survives_chunking() {
        let text = "The quick brown fox, which was very quick, jumped over the lazy dog. \
                    It did so twice! Was it tired? Nobody knows… The end";
        let joined = chunks(text).join(" ");
        let want = crate::spoken::spoken(&normalize(text));
        assert_eq!(joined.split_whitespace().collect::<Vec<_>>(), want.split_whitespace().collect::<Vec<_>>());
    }

    #[test]
    fn empty_and_punctuation_only_input_yield_nothing() {
        assert!(chunks("   \n\n ").is_empty());
        assert!(chunks("...").len() <= 1);
    }
}
