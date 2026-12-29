//! Content type detection. Deliberately conservative about calling text "code":
//! a paragraph containing symbols must stay text.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Image,
    Code,
    Link,
    Audio,
    FileReference,
    Unknown,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Image => "image",
            Kind::Code => "code",
            Kind::Link => "link",
            Kind::Audio => "audio",
            Kind::FileReference => "file_reference",
            Kind::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Kind {
        match s {
            "text" => Kind::Text,
            "image" => Kind::Image,
            "code" => Kind::Code,
            "link" => Kind::Link,
            "audio" => Kind::Audio,
            "file_reference" => Kind::FileReference,
            _ => Kind::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub kind: Kind,
    pub language: Option<&'static str>,
}

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "m4a", "aac", "ogg", "opus", "wma", "aiff"];

/// Files are AUDIO only when every referenced file has an audio extension.
pub fn detect_files<P: AsRef<Path>>(paths: &[P]) -> Kind {
    let all_audio = !paths.is_empty()
        && paths.iter().all(|p| {
            p.as_ref()
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        });
    if all_audio {
        Kind::Audio
    } else {
        Kind::FileReference
    }
}

pub fn detect_text(text: &str) -> Detection {
    let t = text.trim();
    let plain = Detection { kind: Kind::Text, language: None };
    if t.is_empty() {
        return plain;
    }
    if is_link(t) {
        return Detection { kind: Kind::Link, language: None };
    }
    // Only inspect the head of very large clips; enough to decide, bounded cost.
    let head = truncate_chars(t, 20_000);
    match detect_code(t, head) {
        Some(language) => Detection { kind: Kind::Code, language: Some(language) },
        None => plain,
    }
}

pub fn is_link(t: &str) -> bool {
    if t.len() > 4096 || t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    ["http://", "https://", "ftp://", "mailto:", "www."]
        .iter()
        .any(|p| lower.starts_with(p) && lower.len() > p.len() + 2)
}

fn truncate_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

fn detect_code(full: &str, head: &str) -> Option<&'static str> {
    if (full.starts_with('{') && full.ends_with('}')) || (full.starts_with('[') && full.ends_with(']')) {
        if full.len() <= 1_000_000 {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(full) {
                let structured = match &v {
                    serde_json::Value::Object(o) => !o.is_empty(),
                    serde_json::Value::Array(a) => a.iter().any(|x| x.is_object() || x.is_array()),
                    _ => false,
                };
                if structured {
                    return Some("json");
                }
            }
        }
    }
    if head.starts_with("#!/") {
        return Some(if head.lines().next().unwrap_or("").contains("python") { "python" } else { "bash" });
    }
    let lower = head.to_ascii_lowercase();
    if lower.starts_with("<!doctype html") || (head.starts_with('<') && head.ends_with('>') && head.contains("</")) {
        return Some("xml");
    }
    // SQL is commonly written on one line, so require upper-case keywords instead.
    if (head.starts_with("SELECT ") && (head.contains(" FROM ") || head.contains("\nFROM ")))
        || head.starts_with("INSERT INTO ")
        || head.starts_with("CREATE TABLE ")
        || (head.starts_with("UPDATE ") && head.contains(" SET "))
        || head.starts_with("DELETE FROM ")
    {
        return Some("sql");
    }

    let lines: Vec<&str> = head.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.len() < 2 {
        return None;
    }

    const STARTS: &[(&str, &str)] = &[
        ("fn ", "rust"),
        ("pub fn ", "rust"),
        ("pub struct ", "rust"),
        ("use std::", "rust"),
        ("impl ", "rust"),
        ("let mut ", "rust"),
        ("#[", "rust"),
        ("def ", "python"),
        ("from ", "python"),
        ("elif ", "python"),
        ("function ", "javascript"),
        ("const ", "javascript"),
        ("export ", "javascript"),
        ("import ", "javascript"),
        ("let ", "javascript"),
        ("interface ", "typescript"),
        ("#include ", "cpp"),
        ("public class ", "java"),
        ("private ", "java"),
        ("package main", "go"),
        ("func ", "go"),
        ("using System", "csharp"),
        ("namespace ", "csharp"),
        ("@media", "css"),
        ("$ ", "bash"),
        ("npm ", "bash"),
        ("git ", "bash"),
        ("cargo ", "bash"),
        ("sudo ", "bash"),
    ];

    let mut structural = 0usize; // punctuation that prose rarely ends lines with
    let mut keyword = 0usize;
    let mut votes: Vec<(&'static str, usize)> = Vec::new();
    for line in &lines {
        if line.ends_with(';') || line.ends_with('{') || line.ends_with('}') || *line == ");" || line.ends_with("=> {") {
            structural += 1;
        }
        // A keyword only counts when the line also looks syntactic, so that
        // English lines such as "from the desk of..." are not evidence.
        let syntactic = line.contains(['(', '{', '=', ';', ':', '<', '"']) || line.starts_with("import ");
        let shell = ["$ ", "npm ", "git ", "cargo ", "sudo "].iter().any(|p| line.starts_with(p));
        if let Some((_, lang)) = STARTS.iter().find(|(p, _)| line.starts_with(p)) {
            if syntactic || shell {
                keyword += 1;
                match votes.iter_mut().find(|(l, _)| l == lang) {
                    Some(v) => v.1 += 1,
                    None => votes.push((lang, 1)),
                }
            }
        }
    }

    let n = lines.len();
    let css_like = head.contains('{')
        && head.contains('}')
        && lines.iter().filter(|l| l.ends_with(';') && l.contains(':')).count() * 3 >= n;

    let is_code = (keyword >= 1 && structural >= 1 && (keyword + structural) * 3 >= n)
        || (keyword >= 2 && keyword * 2 >= n)
        || (structural >= 3 && structural * 2 >= n)
        || css_like;
    if !is_code {
        return None;
    }

    // Stronger signals override keyword votes shared between languages.
    if head.contains("fn ") && (head.contains("->") || head.contains("let ") || head.contains("::")) {
        return Some("rust");
    }
    if head.contains(": string") || head.contains(": number") || head.contains("interface ") {
        return Some("typescript");
    }
    if lines.iter().any(|l| (l.starts_with("def ") || l.starts_with("class ")) && l.ends_with(':')) {
        return Some("python");
    }
    votes.sort_by(|a, b| b.1.cmp(&a.1));
    Some(match votes.first() {
        Some((lang, _)) => lang,
        None if css_like => "css",
        None => "plaintext",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(s: &str) -> Kind {
        detect_text(s).kind
    }

    #[test]
    fn links() {
        assert_eq!(kind("https://example.com/a?b=1"), Kind::Link);
        assert_eq!(kind("  www.rust-lang.org  "), Kind::Link);
        assert_eq!(kind("mailto:someone@example.com"), Kind::Link);
        assert_eq!(kind("see https://example.com for more"), Kind::Text);
        assert_eq!(kind("https://"), Kind::Text);
    }

    #[test]
    fn prose_with_symbols_stays_text() {
        for s in [
            "Meeting moved (again); see you at 3pm!",
            "Price: $40 {approx}\nTotal = 2 x $20;",
            "Dear Sam,\nfrom the start I wanted this.\nimport duties are high.\nThanks",
            "Shopping list:\n- eggs\n- milk\n- bread",
            "let me know\nif that works",
            "[1]",
            "{not json}",
            "Select a file from the menu\nand press OK",
        ] {
            assert_eq!(kind(s), Kind::Text, "{s}");
        }
    }

    #[test]
    fn code_and_language() {
        let cases = [
            ("fn main() {\n    let x = 1;\n}", "rust"),
            ("def add(a, b):\n    return a + b\n\ndef sub(a, b):\n    return a - b", "python"),
            ("const a = 1;\nfunction go() {\n  return a;\n}", "javascript"),
            ("interface A {\n  name: string;\n}", "typescript"),
            ("{\"name\": \"copier\", \"v\": 1}", "json"),
            ("SELECT id, name FROM users WHERE id = 1", "sql"),
            (".a {\n  color: red;\n  margin: 0;\n}", "css"),
            ("<div>\n  <p>hi</p>\n</div>", "xml"),
            ("#!/bin/sh\necho hi", "bash"),
        ];
        for (src, lang) in cases {
            assert_eq!(detect_text(src), Detection { kind: Kind::Code, language: Some(lang) }, "{src}");
        }
    }

    #[test]
    fn files() {
        assert_eq!(detect_files(&["a.MP3", "b.wav"]), Kind::Audio);
        assert_eq!(detect_files(&["a.mp3", "b.pdf"]), Kind::FileReference);
        assert_eq!(detect_files::<&str>(&[]), Kind::FileReference);
    }
}
