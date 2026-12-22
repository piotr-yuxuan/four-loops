//! Acceptance: an item counts as the owner last accepted it. Whether one is as they accepted it is
//! decided here and nowhere else. An item is a name and the texts of its files; its record holds
//! their digests, as `docs/reference/acceptance.md` gives it. Nothing here touches the disk.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};

use crate::shared::day::Day;
use crate::shared::digest::digest;
use crate::shared::line::after;

/// The folder of the records, from the project's root.
pub const FOLDER: &str = ".four-loops/accepted";

/// What the head of a record tells whoever opens it.
const HEAD: &str =
    "# What the owner accepted, written by `four-loops accept` at a terminal. An edit here accepts nothing.\n";

/// The texts of an item's files, by the files' names.
pub type Texts = BTreeMap<String, String>;

/// An item as its files stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub files: Texts,
    /// The proposal that waits: each text by the name of the file whose place it is to take.
    pub proposal: Texts,
}

/// What the owner accepted of one item, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acceptance {
    #[serde(rename = "concept")]
    pub name: String,
    pub on: Day,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// The digest of each file, by its name.
    pub files: BTreeMap<String, String>,
}

/// How an item's files stand against what the owner accepted, whatever proposal waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Accepted,
    Never,
    /// The files that changed, appeared or went since that day, by their names.
    Changed {
        since: Day,
        files: Vec<String>,
    },
    /// Accepted on that day, and no file is left.
    Gone {
        since: Day,
    },
}

/// What the owner says of an item that awaits them, with the words that they add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Yes(Option<String>),
    No(Option<String>),
    /// Neither yes nor no.
    Nothing,
}

impl Item {
    /// The texts as the proposal would have them: its own, and those that it leaves alone.
    pub fn as_proposed(&self) -> Texts {
        let mut texts = self.files.clone();
        texts.extend(self.proposal.clone());
        texts
    }

    pub fn standing(&self, accepted: Option<&Acceptance>) -> Standing {
        let Some(accepted) = accepted else { return Standing::Never };
        let since = accepted.on;
        if self.files.is_empty() {
            return Standing::Gone { since };
        }
        let mut names: Vec<&String> = self.files.keys().chain(accepted.files.keys()).collect();
        names.sort();
        names.dedup();
        let as_accepted = |name: &String| {
            self.files.get(name).map(|text| digest(text.as_bytes())) == accepted.files.get(name).cloned()
        };
        let files: Vec<String> = names.into_iter().filter(|name| !as_accepted(name)).cloned().collect();
        if files.is_empty() { Standing::Accepted } else { Standing::Changed { since, files } }
    }

    /// Whether the owner has something to say of the item.
    pub fn awaits(&self, accepted: Option<&Acceptance>) -> bool {
        !self.proposal.is_empty() || self.standing(accepted) != Standing::Accepted
    }

    /// The acceptance of the item as proposed, under the name that it then has.
    pub fn accept(&self, name: &str, on: Day, words: Option<String>) -> Acceptance {
        let files = self.as_proposed().into_iter().map(|(file, text)| (file, digest(text.as_bytes()))).collect();
        Acceptance { name: name.to_owned(), on, words, files }
    }
}

impl Acceptance {
    /// Reads a record, or says in one line why it does not read.
    pub fn read(text: &str) -> Result<Acceptance, String> {
        toml::from_str(text).map_err(|error| error.message().replace('\n', " "))
    }

    /// The text of the record.
    pub fn text(&self) -> String {
        format!("{HEAD}{}", toml::to_string(self).expect("an acceptance serializes"))
    }
}

impl Said {
    /// Reads the line that the owner typed: `yes` or `no`, then their words.
    pub fn read(line: &str) -> Said {
        let yes = after("yes", line).map(Said::Yes);
        yes.or_else(|| after("no", line).map(Said::No)).unwrap_or(Said::Nothing)
    }
}

/// The file's name that a name of an item gives: in lowercase, each run of characters other than
/// letters and digits made one hyphen, so that no name leads out of a folder. Two items whose names
/// give the same one are of one name.
pub fn key(name: &str) -> String {
    let mut key = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_alphanumeric() {
            key.push(c);
        } else if !key.ends_with('-') {
            key.push('-');
        }
    }
    key
}

/// The path of an item's record, from the project's root.
pub fn path(name: &str) -> String {
    format!("{FOLDER}/{}.toml", key(name))
}

/// The name of the proposal of a file: `CONCEPT.proposed.md` for `CONCEPT.md`.
pub fn proposal_of(file: &str) -> String {
    let (stem, extension) = file.rsplit_once('.').unwrap_or((file, ""));
    format!("{stem}.proposed.{extension}")
}

/// The name of the file whose place a proposal is to take; none for a file that is no proposal.
pub fn proposed_for(proposal: &str) -> Option<String> {
    let (stem, extension) = proposal.rsplit_once('.')?;
    Some(format!("{}.{extension}", stem.strip_suffix(".proposed")?))
}

/// The lines that change from a text to another, `- ` before each that goes and `+ ` before each that
/// comes. Each group of them stands under the line that `heads` it: the last one above it, in the
/// text that the changed line is of, for which `heads` holds. A line ends at `\n` or `\r\n`, and holds any
/// other carriage return: each is given without its end, so that whoever shows it can show what it holds.
pub fn changes(from: &str, to: &str, heads: fn(&str) -> bool) -> Vec<String> {
    let texts = [from, to].map(|text| text.replace("\r\n", "\n"));
    let [from, to] = texts.each_ref().map(|text| text.split_inclusive('\n').collect::<Vec<_>>());
    let mut shown = Vec::new();
    // The heading of each side, and the one that stands above the line to come.
    let (mut headings, mut above): ([Option<String>; 2], Option<String>) = ([None, None], None);
    for change in TextDiff::from_slices(&from, &to).iter_all_changes() {
        let line = change.value().trim_end_matches('\n');
        let heading = heads(line).then(|| line.to_owned());
        let (side, mark) = match change.tag() {
            ChangeTag::Equal => {
                above = None;
                if heading.is_some() {
                    headings = [heading.clone(), heading];
                }
                continue;
            }
            ChangeTag::Delete => (0, '-'),
            ChangeTag::Insert => (1, '+'),
        };
        if heading.is_some() {
            headings[side] = heading;
        } else if headings[side] != above {
            shown.extend(headings[side].iter().map(|heading| format!("  {heading}")));
        }
        above = headings[side].clone();
        let ended = change.value().ends_with('\n');
        let end = if ended { "" } else { "   (the text ends here, without an end of line)" };
        shown.push(format!("{mark} {line}{end}"));
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(files: &[(&str, &str)]) -> Texts {
        files.iter().map(|(file, text)| (file.to_string(), text.to_string())).collect()
    }

    fn item(files: &[(&str, &str)], proposal: &[(&str, &str)]) -> Item {
        Item { name: "Run".into(), files: texts(files), proposal: texts(proposal) }
    }

    fn day(text: &str) -> Day {
        text.parse().unwrap()
    }

    #[test]
    fn an_item_counts_as_last_accepted_until_a_file_changes_appears_or_goes() {
        let since = day("2026-12-22");
        let both = [("CONCEPT.als", "sig A {}\n"), ("CONCEPT.md", "# Run\n")];
        let accepted = item(&both, &[]).accept("Run", since, None);
        let standing = |files: &[(&str, &str)]| item(files, &[]).standing(Some(&accepted));
        let changed =
            |files: &[&str]| Standing::Changed { since, files: files.iter().map(|f| f.to_string()).collect() };
        assert_eq!(item(&both, &[]).standing(None), Standing::Never);
        assert_eq!(standing(&both), Standing::Accepted);
        assert_eq!(standing(&[both[0], ("CONCEPT.md", "# Run\r\n")]), Standing::Accepted, "a checkout on Windows");
        assert_eq!(standing(&[both[0], ("CONCEPT.md", "# Run.\n")]), changed(&["CONCEPT.md"]));
        assert_eq!(standing(&both[1..]), changed(&["CONCEPT.als"]), "claims removed");
        assert_eq!(standing(&[]), Standing::Gone { since });
        let entry_alone = item(&both[1..], &[]).accept("Run", since, None);
        assert_eq!(item(&both, &[]).standing(Some(&entry_alone)), changed(&["CONCEPT.als"]), "claims added");
    }

    #[test]
    fn a_proposal_awaits_and_is_what_is_accepted() {
        let proposed =
            item(&[("CONCEPT.md", "# Run\n"), ("CONCEPT.als", "sig A {}\n")], &[("CONCEPT.md", "# Session\n")]);
        let before = Item { proposal: Texts::new(), ..proposed.clone() }.accept("Run", day("2026-12-22"), None);
        assert_eq!(proposed.standing(Some(&before)), Standing::Accepted, "the files stand, whatever is proposed");
        assert!(proposed.awaits(Some(&before)));
        let after = proposed.accept("Session", day("2026-12-23"), None);
        let taken = Item { name: "Session".into(), files: proposed.as_proposed(), proposal: Texts::new() };
        assert!(!taken.awaits(Some(&after)));
        assert_eq!(taken.files, texts(&[("CONCEPT.md", "# Session\n"), ("CONCEPT.als", "sig A {}\n")]));
    }

    #[test]
    fn a_record_keeps_its_day_its_words_and_its_digests() {
        let words = "\"An interrupted run\"\nmay start again.";
        let accepted = item(&[("CONCEPT.md", "abc")], &[]).accept("Run", day("2026-12-22"), Some(words.into()));
        let text = accepted.text();
        assert_eq!(Acceptance::read(&text).unwrap(), accepted);
        // The digest of `abc` is the example of FIPS 180-2, appendix B.1.
        let digest = "\"CONCEPT.md\" = \"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\"";
        for line in ["concept = \"Run\"", "on = 2026-12-22", "[files]", digest] {
            assert!(text.lines().any(|written| written == line), "{line}:\n{text}");
        }
        assert!(!item(&[], &[]).accept("Run", day("2026-12-22"), None).text().contains("words"));
        let marked = format!("<<<<<<< HEAD\n{text}");
        assert!(!Acceptance::read(&marked).unwrap_err().contains('\n'));
    }

    #[test]
    fn the_first_word_alone_accepts_or_declines() {
        let words = |words: &str| Some(words.to_owned());
        for (line, said) in [
            ("yes", Said::Yes(None)),
            ("Yes, an interrupted run may start again.", Said::Yes(words("an interrupted run may start again."))),
            ("no", Said::No(None)),
            ("no, a job may start again", Said::No(words("a job may start again"))),
            ("", Said::Nothing),
            ("not yet", Said::Nothing),
            ("yesterday's was better", Said::Nothing),
            ("y", Said::Nothing),
        ] {
            assert_eq!(Said::read(line), said, "{line:?}");
        }
    }

    #[test]
    fn no_name_leads_out_of_the_folder_of_the_records() {
        for (name, file) in [
            ("Run", "run"),
            ("Photo album", "photo-album"),
            ("Photo  /  album", "photo-album"),
            ("../../etc/passwd", "-etc-passwd"),
            ("Été 2", "été-2"),
        ] {
            assert_eq!(path(name), format!(".four-loops/accepted/{file}.toml"));
        }
    }

    #[test]
    fn a_proposal_is_named_after_its_file_and_back() {
        for (file, proposal) in [("CONCEPT.md", "CONCEPT.proposed.md"), ("CONCEPT.als", "CONCEPT.proposed.als")] {
            assert_eq!(proposal_of(file), proposal);
            assert_eq!(proposed_for(proposal).as_deref(), Some(file));
            assert_eq!(proposed_for(file), None);
        }
        assert_eq!(proposed_for("Makefile"), None);
    }

    #[test]
    fn each_group_of_changed_lines_stands_under_its_heading() {
        let heads = |line: &str| line.starts_with('#');
        let entry = |using: &str, avoiding: &str| {
            format!(
                "# Run\n\n## Words to use\n\n- run\n{using}- outcome\n\n## Words to avoid\n\n- job\n{avoiding}- result\n"
            )
        };
        assert_eq!(
            changes(&entry("- status\n", ""), &entry("", "- status\n"), heads),
            ["  ## Words to use", "- - status", "  ## Words to avoid", "+ - status"]
        );
        assert_eq!(
            changes(&entry("", ""), &entry("", "").replace("# Run", "# Session"), heads),
            ["- # Run", "+ # Session"]
        );
        // Two groups of one section each have the heading, since lines that stay lie between them.
        let twice = changes("# A\n1\n2\n3\n", "# A\n1a\n2\n3a\n", heads);
        assert_eq!(twice, ["  # A", "- 1", "+ 1a", "  # A", "- 3", "+ 3a"]);
        assert!(changes("# A\r\n1\r\n", "# A\n1\n", heads).is_empty(), "ends of lines alone change nothing");
        assert!(changes("# A\n1\n", "# A\n1", heads)[2].contains("without an end of line"));
        // What follows a carriage return alone begins no line, and so heads nothing.
        assert_eq!(changes("# A\n1\n", "# A\n1\r# B\n2\n", heads), ["  # A", "- 1", "+ 1\r# B", "+ 2"]);
    }

    #[test]
    fn a_new_section_is_shown_as_its_own_heading() {
        let heads = |line: &str| line.starts_with('#');
        assert_eq!(changes("# A\n1\n", "# A\n1\n# B\n2\n", heads), ["+ # B", "+ 2"]);
    }
}
