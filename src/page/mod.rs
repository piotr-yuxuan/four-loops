// SPDX-License-Identifier: EUPL-1.2
//! The page: the project's words, given to every agent before it writes. Its form is that of
//! `docs/reference/page.md`. An item is whatever has a line: its name, its folder, what it is for.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

use crate::shared::sentence;

/// The file that holds the page, at the project's root.
pub const HOST: &str = "AGENTS.md";

/// The file of an item's folder that gives an agent the item's entry when it opens a file there.
pub const FOLDER_FILE: &str = "CLAUDE.md";

/// How the line of the opening marker begins, whatever follows on it, and the whole line of the closing one.
const OPENS: &str = "<!-- four-loops:page";
const CLOSES: &str = "<!-- /four-loops:page -->";

/// The line of one item, on one line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    name: String,
    folder: String,
    purpose: String,
    avoided: Vec<String>,
    /// What the line calls that which no other item does.
    alone: &'static str,
    done_here: String,
}

impl Line {
    /// The line of an item in its folder, a path from the project's root: the first sentence of its
    /// purpose, and what is done there and nowhere else.
    pub fn new(name: &str, folder: &str, purpose: &str, done_here: &str) -> Line {
        Line {
            name: name.to_owned(),
            folder: folder.to_owned(),
            purpose: ended(&sentence::first(purpose)),
            avoided: Vec::new(),
            alone: "Done only there",
            done_here: ended(&sentence::clause(done_here)),
        }
    }

    /// Adds a word to avoid, with what to say instead and with a note, where there are some.
    pub fn avoiding(mut self, word: &str, instead: Option<&str>, note: Option<&str>) -> Line {
        let said = [instead.map(|instead| format!("say {instead}")), note.map(str::to_owned)];
        let said: Vec<String> = said.into_iter().flatten().collect();
        self.avoided.push(if said.is_empty() { word.to_owned() } else { format!("{word} ({})", said.join(", ")) });
        self
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "- **{}** (`{}/`): {}", self.name, self.folder, self.purpose)?;
        if !self.avoided.is_empty() {
            write!(f, " Avoid: {}.", self.avoided.join(", "))?;
        }
        write!(f, " {}: {}", self.alone, self.done_here)
    }
}

/// A clause with a mark at its end, since another follows it on the line.
fn ended(clause: &str) -> String {
    let mark = if clause.ends_with(['.', '?', '!']) { "" } else { "." };
    format!("{clause}{mark}")
}

/// The page of a project: its opening, then its lines, by folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    opening: String,
    /// What stands between the opening and the lines, where there are some.
    above: &'static str,
    lines: Vec<Line>,
    /// The lines of the items that are only proposed, by folder, which come last.
    proposed: BTreeMap<String, String>,
}

/// What of a page, as it is written, differs from what it is to be.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutOfStep {
    /// Anything but the items' lines: the markers, the opening, the order, a line that is no item's.
    pub opening: bool,
    /// The names of the items whose line differs, is missing or is left over.
    pub names: BTreeSet<String>,
}

/// A marker of the page that has no other half, or that begins a second page, by its line in the host text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpaired {
    pub line: usize,
}

impl fmt::Display for Unpaired {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "this marker of the page is not one of a single pair: keep one line that begins with `{OPENS}` and, \
             below it, one line `{CLOSES}`, or neither"
        )
    }
}

impl Page {
    /// The page of these lines, whose opening names the folder of the synchronizations and that of the
    /// shared values, paths from the project's root.
    pub fn new(syncs: &str, shared: &str, lines: Vec<Line>) -> Page {
        Page::opened(OPENING.replace("{syncs}", syncs).replace("{shared}", shared), ABOVE, lines)
    }

    /// The page of these lines where no code lies in the items' folders, which are below this one, a path from the
    /// project's root: it says nothing of where code goes.
    pub fn of_words(items: &str, mut lines: Vec<Line>) -> Page {
        lines.iter_mut().for_each(|line| line.alone = "Done by it alone");
        Page::opened(OPENING_OF_WORDS.replace("{answers}", &who_answers(items)), ABOVE_WORDS, lines)
    }

    fn opened(opening: String, above: &'static str, mut lines: Vec<Line>) -> Page {
        lines.sort_by(|one, other| one.folder.cmp(&other.folder));
        Page { opening, above, lines, proposed: BTreeMap::new() }
    }

    /// Adds the line of an item that is only proposed: its name and its folder, and nothing of what its text says,
    /// which is not the owner's yet.
    pub fn proposing(mut self, name: &str, folder: &str) -> Page {
        let line = format!(
            "- **{name}** (`{folder}/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`."
        );
        self.proposed.insert(folder.to_owned(), line);
        self
    }

    /// The host text with this page: in the place of the one that it holds, else at its end. The rest of
    /// the text stays as it was.
    pub fn put(&self, host: &str) -> Result<String, Unpaired> {
        if let Some(place) = place(host)? {
            return Ok(format!("{}{self}{}", &host[..place.start], &host[place.end..]));
        }
        Ok(added(host, &self.to_string()))
    }

    /// What differs between this page and the one that a host text holds; nothing when they are in step.
    pub fn verify(&self, host: &str) -> Result<OutOfStep, Unpaired> {
        let written = place(host)?.map_or("", |place| &host[place]).replace("\r\n", "\n");
        let in_step = written == self.to_string();
        // The sentence above the lines comes and goes with them, so that it is compared with those written there.
        let headed = written.contains(self.above) == written.lines().any(|line| named(line).is_some());
        let (given, written) = (self.to_string().replacen(self.above, "", 1), written.replacen(self.above, "", 1));
        let (given, written): (Vec<&str>, Vec<&str>) = (given.lines().collect(), written.lines().collect());
        let pick = |from: &[&str], other: &[&str], common: bool| -> Vec<String> {
            from.iter().filter(|line| other.contains(line) == common).map(|line| (*line).to_owned()).collect()
        };
        let differing = [pick(&given, &written, false), pick(&written, &given, false)].concat();
        let names: BTreeSet<String> = differing.iter().filter_map(|line| named(line)).map(str::to_owned).collect();
        let opening = !headed
            || differing.iter().any(|line| named(line).is_none())
            || pick(&given, &written, true) != pick(&written, &given, true)
            || (names.is_empty() && !in_step);
        Ok(OutOfStep { opening, names })
    }
}

/// The page between its markers, without the end of the last line.
impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{OPENS}: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->")?;
        f.write_str(&self.opening)?;
        if !(self.lines.is_empty() && self.proposed.is_empty()) {
            f.write_str(self.above)?;
        }
        for line in self.lines.iter().map(Line::to_string).chain(self.proposed.values().cloned()) {
            writeln!(f, "{line}")?;
        }
        write!(f, "{CLOSES}")
    }
}

/// The name of the item whose line this is, if it is one's.
fn named(line: &str) -> Option<&str> {
    line.strip_prefix("- **")?.split_once("** (`").map(|(name, _)| name)
}

/// The page that a host text holds, without its markers, as it stands; none where it has no single pair of them.
pub fn text(host: &str) -> Option<String> {
    let lines: Vec<&str> = host[place(host).ok()??].lines().collect();
    Some(lines[1..lines.len() - 1].join("\n"))
}

/// Where the page stands in a host text, from its opening marker to its closing one, if it does.
fn place(host: &str) -> Result<Option<Range<usize>>, Unpaired> {
    let mut markers: Vec<(usize, bool, Range<usize>)> = Vec::new();
    let mut start = 0;
    for (index, line) in host.split_inclusive('\n').enumerate() {
        let content = line.trim_end();
        if content.starts_with(OPENS) || content == CLOSES {
            markers.push((index + 1, content != CLOSES, start..start + content.len()));
        }
        start += line.len();
    }
    match markers.as_slice() {
        [] => Ok(None),
        [(_, true, opening), (_, false, closing)] => Ok(Some(opening.start..closing.end)),
        [(line, ..)] | [(line, false, _), ..] | [_, (line, true, _), ..] | [_, _, (line, ..), ..] => {
            Err(Unpaired { line: *line })
        }
    }
}

/// A text with more lines at its end, after a blank one.
pub fn added(text: &str, lines: &str) -> String {
    let gap = match text {
        "" => "",
        _ if text.ends_with("\n\n") => "",
        _ if text.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    format!("{text}{gap}{lines}\n")
}

/// The text of an agent's instructions, as they are written, with the line that imports a file: at its end,
/// unless the text holds that line.
pub fn importing(file: &str, written: &str) -> String {
    let import = format!("@{file}");
    if written.lines().any(|line| line.trim_end() == import) { written.to_owned() } else { added(written, &import) }
}

/// The file of an item's folder, from what is written there: it imports the item's entry, a file of the same
/// folder, and keeps what somebody wrote beside that.
pub fn folder_file(entry: &str, written: &str) -> String {
    if !written.is_empty() {
        return importing(entry, written);
    }
    format!(
        "<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in {entry}. -->\n@{entry}\n"
    )
}

/// What the page begins with. It is paid for in every session: each sentence tells an agent what to do.
const OPENING: &str = r#"## The words of this project

Each concept of this project is one idea, with one folder. Its entry, the `CONCEPT.md` of that folder, says
in the owner's words what it means: read it before you write there.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you add a type or a function, look for the concept that already holds the idea, and extend it.
- Before you name a new type or function, run `four-loops ask <word>`: it says what the word means here and
  which names hold it.
- What is done in one concept is done there and nowhere else.
- No concept's folder imports another's. A reaction between concepts lives in `{syncs}/`; a name, a path or
  another value without meaning lives in `{shared}/`.
- A value with meaning stays in the concept whose actions produce it. Others reach it through a
  synchronization, never by a copy.
- Only the owner changes an entry, or its claims, `CONCEPT.als`. To propose a change, write the whole new text
  to `CONCEPT.proposed.md`, or `CONCEPT.proposed.als`, in the same folder, and ask the owner to run
  `four-loops accept <concept>`. Where such a file is there already, go on from it: it waits for the owner too.
  When an edit is refused with "File is in a directory that is denied by your permission settings", this is why.
- Before each commit, run `four-loops check` and mend every error. What awaits the owner is no error.
"#;

/// What stands between the opening and the lines, where there are some.
const ABOVE: &str = "\nThe concepts, each with its folder:\n\n";

/// The file that says who answers for the items below this folder, where no code lies beside them.
pub fn who_answers(items: &str) -> String {
    format!("{items}/README.md")
}

/// What the page begins with where no code lies in the items' folders, `{answers}` being the file that says who answers
/// for them.
const OPENING_OF_WORDS: &str = r#"## The words of this project

Each word below names one idea of this project. Its entry, the `CONCEPT.md` in the folder named beside it, says
what it means.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you name a type or a function after one of them, or change what it does, read its entry.
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
- Where `four-loops` is installed, `four-loops ask <word>` says what a word means here and which names hold it.
- Only whoever answers for the words, whom `{answers}` names, changes an entry. To propose a change, write
  the whole new text to `CONCEPT.proposed.md` in the same folder, and tell them. Where such a file is there
  already, go on from it.
"#;

/// What stands between that opening and the lines, where there are some.
const ABOVE_WORDS: &str = "\nThe words, each with the folder of its entry:\n\n";

#[cfg(test)]
mod tests {
    use super::*;

    /// The line of the design's example.
    const RUN: &str = "- **Run** (`src/run/`): carry out a piece of work and say how it ended, so that nobody has to \
                       guess whether it was done. Avoid: result (say outcome), job (say run), status (say outcome, \
                       once the run has ended). Done only there: deciding how a piece of work ended.";

    fn run() -> Line {
        let purpose = "Carry out a piece of work and say how it ended,\nso that nobody has to guess whether it was \
                       done. A second sentence is left to the entry.";
        Line::new("Run", "src/run", purpose, "Deciding how a piece\nof work ended.")
            .avoiding("result", Some("outcome"), None)
            .avoiding("job", Some("run"), None)
            .avoiding("status", Some("outcome"), Some("once the run has ended"))
    }

    fn shelf() -> Line {
        Line::new("Shelf", "src/shelf", "Keep books.", "Deciding where a book stands.")
    }

    fn page(lines: Vec<Line>) -> Page {
        Page::new("src/syncs", "src/shared", lines)
    }

    fn out_of_step(opening: bool, names: &[&str]) -> Result<OutOfStep, Unpaired> {
        Ok(OutOfStep { opening, names: names.iter().map(|name| (*name).to_owned()).collect() })
    }

    #[test]
    fn a_line_holds_what_an_agent_needs_before_it_writes() {
        assert_eq!(run().to_string(), RUN);
    }

    #[test]
    fn a_line_without_words_to_avoid_does_not_speak_of_them() {
        assert_eq!(
            shelf().to_string(),
            "- **Shelf** (`src/shelf/`): keep books. Done only there: deciding where a book stands."
        );
    }

    #[test]
    fn a_word_to_avoid_that_nothing_replaces_gives_its_reason_or_stands_bare() {
        let line = shelf().avoiding("rule", None, Some("a claim is to be broken")).avoiding("layer", None, None);
        assert!(line.to_string().contains(" Avoid: rule (a claim is to be broken), layer. "), "{line}");
    }

    #[test]
    fn the_purpose_is_cut_after_its_first_sentence_alone() {
        for (purpose, given) in [
            ("Is it version 1.2? Say so.", "is it version 1.2?"),
            ("Stop! Then go.", "stop!"),
            ("Keep a.b\n\nand more", "keep a.b and more."),
            ("SQL is read. More.", "SQL is read."),
            ("A picture has a place.", "a picture has a place."),
        ] {
            let line = Line::new("Run", "src/run", purpose, "Reading.").to_string();
            assert_eq!(line, format!("- **Run** (`src/run/`): {given} Done only there: reading."));
        }
    }

    #[test]
    fn the_page_names_the_folders_of_the_settings_and_sorts_its_lines_by_folder() {
        let text = Page::new("lib/reactions", "lib/values", vec![shelf(), run()]).to_string();
        assert!(text.starts_with("<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; "));
        assert!(text.contains("\n## The words of this project\n"));
        assert!(text.contains("`lib/reactions/`") && text.contains("`lib/values/`"), "{text}");
        assert!(text.ends_with(&format!("\n\n{RUN}\n{}\n<!-- /four-loops:page -->", shelf())), "{text}");
    }

    #[test]
    fn a_page_without_concepts_has_no_sentence_for_them() {
        let above = "\nThe concepts, each with its folder:\n\n";
        let none = page(vec![]);
        assert!(!none.to_string().contains("The concepts, each"), "{none}");
        assert!(none.to_string().ends_with("What awaits the owner is no error.\n<!-- /four-loops:page -->"), "{none}");
        let one = page(vec![]).proposing("Loan", "src/loan");
        assert!(one.to_string().contains(&format!("{above}- **Loan** (`src/loan/`): ")), "{one}");
        // The sentence comes with the first line, whose name alone is told.
        for (given, written, expected) in [
            (&one, none.to_string(), out_of_step(false, &["Loan"])),
            (&none, one.to_string(), out_of_step(false, &["Loan"])),
            (&one, one.to_string().replace(above, "\n"), out_of_step(true, &[])),
            (&none, none.to_string().replace("<!-- /", &format!("{above}<!-- /")), out_of_step(true, &[])),
        ] {
            assert_eq!(given.verify(&written), expected, "{written}");
        }
    }

    #[test]
    fn what_is_only_proposed_comes_after_the_others_by_folder() {
        let page = page(vec![run()]).proposing("Queue", "src/queue").proposing("Loan", "src/loan").to_string();
        let waits = "only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.";
        let lines = format!("{RUN}\n- **Loan** (`src/loan/`): {waits}\n- **Queue** (`src/queue/`): {waits}\n<!-- /");
        assert!(page.contains(&lines), "{page}");
    }

    #[test]
    fn the_page_says_when_to_ask() {
        let text = page(vec![]).to_string();
        assert!(text.contains("\n- Before you name a new type or function, run `four-loops ask <word>`: "), "{text}");
    }

    #[test]
    fn a_page_takes_the_place_of_the_former_one_and_nothing_else_moves() {
        let around = |page: &Page| format!("# A project\r\n\n{page}\n\nMore.  \nNo end of line");
        let host = around(&page(vec![shelf()]));
        let now = page(vec![shelf(), run()]);
        assert_eq!(now.put(&host).unwrap(), around(&now));
        assert_eq!(now.put(&around(&now)).unwrap(), around(&now), "a second time changes nothing");
    }

    #[test]
    fn a_text_without_marks_gets_the_page_at_its_end() {
        let page = page(vec![run()]);
        for (host, before) in [("", ""), ("# A\n", "# A\n\n"), ("# A\n\n", "# A\n\n"), ("# A", "# A\n\n")] {
            assert_eq!(page.put(host).unwrap(), format!("{before}{page}\n"), "{host:?}");
        }
    }

    #[test]
    fn a_page_that_is_put_is_in_step() {
        let page = page(vec![run(), shelf()]);
        let host = page.put("# A project\n").unwrap();
        assert_eq!(page.verify(&host), out_of_step(false, &[]));
        assert_eq!(page.verify(&host.replace('\n', "\r\n")), out_of_step(false, &[]), "with Windows line endings");
    }

    #[test]
    fn what_is_out_of_step_is_told_by_name() {
        let given = page(vec![run(), shelf()]);
        let host = given.put("").unwrap();
        for (written, expected) in [
            (host.replace("keep books", "keep papers"), out_of_step(false, &["Shelf"])),
            (host.replace(RUN, ""), out_of_step(true, &["Run"])),
            (page(vec![run()]).put("").unwrap(), out_of_step(false, &["Shelf"])),
            (host.replace("## The words", "## Some words"), out_of_step(true, &[])),
            (host.replace("\n- **Shelf", "\nA line of nobody.\n- **Shelf"), out_of_step(true, &[])),
            (host.replace(RUN, &format!("{}\n{RUN}", shelf())), out_of_step(true, &[])),
            ("# A project\n".into(), out_of_step(true, &["Run", "Shelf"])),
        ] {
            assert_eq!(given.verify(&written), expected, "{written}");
        }
        assert_eq!(page(vec![run()]).verify(&host), out_of_step(false, &["Shelf"]), "a line left over");
    }

    #[test]
    fn marks_that_are_no_single_pair_are_refused_by_their_line() {
        let (opens, closes) = ("<!-- four-loops:page -->", "<!-- /four-loops:page -->");
        for (host, line) in [
            (format!("a\n{opens}\nb\n"), 2),
            (format!("a\nb\n{closes}\n"), 3),
            (format!("{closes}\n{opens}\n"), 1),
            (format!("{opens}\n{opens}\n{closes}\n"), 2),
            (format!("{opens}\n{closes}\n{opens}\n{closes}\n"), 3),
        ] {
            let page = page(vec![run()]);
            assert_eq!(page.put(&host), Err(Unpaired { line }), "{host}");
            assert_eq!(page.verify(&host), Err(Unpaired { line }), "{host}");
        }
        for marker in ["`<!-- four-loops:page`", "`<!-- /four-loops:page -->`"] {
            assert!(Unpaired { line: 1 }.to_string().contains(marker), "{marker}");
        }
    }

    #[test]
    fn the_page_is_read_between_its_marks_and_as_it_stands() {
        let (opens, closes) = ("<!-- four-loops:page: written by hand -->", "<!-- /four-loops:page -->");
        for (host, page) in [
            (format!("a\n{opens}\nb\n\nc\n{closes}\nd\n"), Some("b\n\nc")),
            (format!("{opens}\r\nb\r\nc\r\n{closes}"), Some("b\nc")),
            (format!("{opens}\n{closes}\n"), Some("")),
            (format!("a\n{opens}\nb\n"), None),
            ("a\n".into(), None),
        ] {
            assert_eq!(text(&host).as_deref(), page, "{host:?}");
        }
    }

    #[test]
    fn a_folders_file_says_who_writes_it_and_imports_the_entry() {
        let file = folder_file("CONCEPT.md", "");
        let lines: Vec<&str> = file.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("<!-- ") && lines[0].contains("`four-loops page`") && lines[0].ends_with(" -->"));
        assert_eq!(lines[1], "@CONCEPT.md");
        assert!(file.ends_with('\n'));
    }

    #[test]
    fn a_folders_file_keeps_what_somebody_wrote_there() {
        for (written, file) in [
            ("Mind the books.\n", "Mind the books.\n\n@CONCEPT.md\n"),
            ("See @CONCEPT.md first.", "See @CONCEPT.md first.\n\n@CONCEPT.md\n"),
            ("@CONCEPT.md\r\nMind the books.\r\n", "@CONCEPT.md\r\nMind the books.\r\n"),
        ] {
            assert_eq!(folder_file("CONCEPT.md", written), file);
            assert_eq!(folder_file("CONCEPT.md", file), file, "a second time changes nothing");
        }
    }
}
