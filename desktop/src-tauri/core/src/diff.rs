//! Line diff using the Myers algorithm. Inputs are never modified.
use serde::Serialize;
use similar::{Algorithm, ChangeTag, TextDiff};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiffLine {
    /// "same", "add" or "remove"
    pub tag: &'static str,
    pub old_no: Option<usize>,
    pub new_no: Option<usize>,
    pub text: String,
}

pub fn diff_lines(old: &str, new: &str) -> Vec<DiffLine> {
    // Normalise line endings and the final newline so they do not show as edits.
    let norm = |s: &str| {
        let mut n = s.replace("\r\n", "\n");
        if !n.ends_with('\n') {
            n.push('\n');
        }
        n
    };
    let (old, new) = (norm(old), norm(new));
    TextDiff::configure()
        .algorithm(Algorithm::Myers)
        .timeout(std::time::Duration::from_secs(2))
        .diff_lines(&old, &new)
        .iter_all_changes()
        .map(|c| DiffLine {
            tag: match c.tag() {
                ChangeTag::Equal => "same",
                ChangeTag::Insert => "add",
                ChangeTag::Delete => "remove",
            },
            old_no: c.old_index().map(|i| i + 1),
            new_no: c.new_index().map(|i| i + 1),
            text: c.value().trim_end_matches('\n').to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additions_and_removals() {
        let d = diff_lines("a\nb\nc", "a\r\nB\r\nc\r\nd\r\n");
        let tags: Vec<_> = d.iter().map(|l| (l.tag, l.text.as_str())).collect();
        assert_eq!(tags, [("same", "a"), ("remove", "b"), ("add", "B"), ("same", "c"), ("add", "d")]);
    }
}
