//! Entries: one Markdown file per concept, `<stem>.<locale>.md` beside its `<stem>.als`,
//! opened by TOML front matter between `+++` lines.
//!
//! An entry translates declarations of the specification. It records the digest of the
//! fragment it translates when it is approved, so that a change to the specification leaves
//! the entry out of step until it is redrafted and approved again. An entry with no
//! declaration is provisional: English only, not yet formalised, part of the baseline.

use std::ops::Range;

use serde::Deserialize;

use crate::vocabulary::Avoid;

/// The front matter of an entry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Front {
    /// The concept's name, as people say it.
    pub concept: String,
    pub tier: Tier,
    /// The declarations of the specification that the entry translates, by name: a signature,
    /// a field as `Sig.field`, a function or a predicate. None for a provisional entry.
    #[serde(default)]
    pub alloy: Vec<String>,
    /// Words to avoid for this concept, each `word`, `word: sense` or a table.
    #[serde(default)]
    pub avoid: Vec<Avoid>,
    /// The digest of the translated fragment when the entry was approved; set by four-loops.
    #[serde(default)]
    pub digest: Option<String>,
}

/// Where a concept sits: in the kernel, as a part of a kernel concept, derived from them, or
/// in the context, as words on which nothing depends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    Kernel,
    Part,
    Derived,
    Context,
}

/// One entry: its front matter and its Markdown body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub front: Front,
    pub body: String,
}

const FENCE: &str = "+++";

/// Where the front matter lies in an entry's text: between the opening line `+++`, after an
/// optional byte order mark, and the next line `+++`.
fn front_matter(text: &str) -> Result<Range<usize>, String> {
    let rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = rest
        .strip_prefix(FENCE)
        .and_then(|rest| rest.strip_prefix('\n').or_else(|| rest.strip_prefix("\r\n")))
        .ok_or("an entry opens with a line `+++`, then its TOML front matter")?;
    let end = rest
        .match_indices(FENCE)
        .find(|(at, _)| *at == 0 || rest[..*at].ends_with('\n'))
        .map(|(at, _)| at)
        .ok_or("the front matter ends with a line `+++`")?;
    let start = text.len() - rest.len();
    Ok(start..start + end)
}

/// The stem of an entry's path, `loan` for `loan.en-GB.md` or `lending/.concepts/loan.en-GB.md`:
/// that of its pair's file, `loan.als`.
pub fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let named = name.strip_suffix(".md").unwrap_or(name);
    named.rsplit_once('.').map_or(named, |(stem, _)| stem)
}

impl Entry {
    /// Reads an entry, or says why it cannot.
    pub fn read(text: &str) -> Result<Entry, String> {
        let front = front_matter(text)?;
        let body = text[front.end + FENCE.len()..].trim_start_matches(['\r', '\n']).to_owned();
        let front: Front = toml::from_str(&text[front]).map_err(|error| format!("front matter: {error}"))?;
        Ok(Entry { front, body })
    }

    /// An entry's text with its digest set, or removed when there is none: every other line
    /// stays as its author wrote it.
    pub fn stamped(text: &str, digest: Option<&str>) -> Result<String, String> {
        let range = front_matter(text)?;
        let mut front: toml_edit::DocumentMut =
            text[range.clone()].parse().map_err(|error| format!("front matter: {error}"))?;
        match digest {
            Some(digest) => front["digest"] = toml_edit::value(digest),
            None => drop(front.remove("digest")),
        }
        Ok(format!("{}{front}{}", &text[..range.start], &text[range.end..]))
    }

    /// Whether the entry is English only: it translates no declaration yet.
    pub fn provisional(&self) -> bool {
        self.front.alloy.is_empty()
    }

    /// The words to avoid as people read them: each with the sense in which it is avoided, and what
    /// to say when that is not the concept's name.
    pub fn avoided(&self) -> impl Iterator<Item = String> + '_ {
        let name = &self.front.concept;
        self.front.avoid.iter().filter_map(|word| word.rejected(name)).map(move |rejected| {
            let instead: Vec<&str> = rejected.instead.iter().filter(|word| *word != name).map(String::as_str).collect();
            let instead = (!instead.is_empty()).then(|| format!("say {}", instead.join(" or ")));
            let notes: Vec<String> = rejected.sense.iter().cloned().chain(instead).collect();
            let notes = if notes.is_empty() { String::new() } else { format!(" ({})", notes.join("; ")) };
            rejected.phrase() + &notes
        })
    }

    /// The entry's first paragraph, on one line however its author broke it: what the concept
    /// means, in short.
    pub fn summary(&self) -> String {
        let lines = self.body.lines().map(str::trim).skip_while(|line| line.is_empty() || line.starts_with('#'));
        lines.take_while(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELATION: &str = "+++\nconcept = \"Relation\"\ntier = \"kernel\"\nalloy = [\"Relation\"]\n\
        avoid = [\"object\", \"source: for a base relation\"]\n+++\n\n# Relation\n\n\
        A named set of rows with named columns that SQL names.\n\nMore.\n";

    #[test]
    fn an_entry_reads_its_front_matter_and_body() {
        let entry = Entry::read(RELATION).unwrap();
        assert_eq!(entry.front.concept, "Relation");
        assert_eq!(entry.front.tier, Tier::Kernel);
        assert_eq!(entry.front.avoid.len(), 2);
        assert!(entry.front.digest.is_none());
        assert_eq!(entry.summary(), "A named set of rows with named columns that SQL names.");
        assert!(!entry.provisional());
        let broken = RELATION.replace("columns that", "columns\nthat");
        assert_eq!(Entry::read(&broken).unwrap().summary(), entry.summary(), "an author may break a line");
    }

    #[test]
    fn a_stamp_sets_the_digest_and_keeps_the_rest_as_written() {
        let written = RELATION.replace(
            "avoid = [\"object\", \"source: for a base relation\"]",
            "# Words people reach for.\navoid = [\n  \"object\",\n  \"source: for a base relation\",\n]",
        );
        let stamped = Entry::stamped(&written, Some("sha256:00")).unwrap();
        assert_eq!(stamped, written.replace("]\n+++", "]\ndigest = \"sha256:00\"\n+++"));
        let mut expected = Entry::read(&written).unwrap();
        expected.front.digest = Some("sha256:00".into());
        assert_eq!(Entry::read(&stamped).unwrap(), expected);
        let restamped = Entry::stamped(&stamped, Some("sha256:11")).unwrap();
        assert_eq!(restamped, stamped.replace("sha256:00", "sha256:11"));
        assert_eq!(Entry::stamped(&stamped, None).unwrap(), written);
        let marked = format!("\u{feff}{written}");
        assert_eq!(Entry::stamped(&marked, None).unwrap(), marked);
    }

    #[test]
    fn an_entry_without_front_matter_or_with_unknown_fields_is_refused() {
        assert!(Entry::read("# Relation\n").unwrap_err().contains("opens with"));
        assert!(Entry::read("+++\nconcept = \"R\"\n").unwrap_err().contains("ends with"));
        let unknown = RELATION.replace("tier = \"kernel\"", "tier = \"kernel\"\ncolour = 1");
        assert!(Entry::read(&unknown).unwrap_err().contains("front matter"));
    }

    #[test]
    fn an_entry_with_no_declaration_is_provisional() {
        let entry = Entry::read("+++\nconcept = \"routine\"\ntier = \"context\"\n+++\nA stored procedure.\n").unwrap();
        assert!(entry.provisional());
    }
}
