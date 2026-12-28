// SPDX-License-Identifier: EUPL-1.2
//! Concepts: what each idea of a project is for, in the owner's words. The format of an entry, as
//! `docs/reference/entry.md` gives it, is read here and nowhere else.

use std::collections::BTreeSet;

use crate::shared::sentence;

/// The name of an entry's file, in the folder of its concept.
pub const FILE: &str = "CONCEPT.md";

/// The sections of an entry, and whether each may be left out.
const SECTIONS: [(&str, bool); 9] = [
    (PURPOSE, false),
    ("Operational principle", false),
    (STATE, false),
    (ACTIONS, false),
    (WORDS_TO_USE, true),
    (WORDS_TO_AVOID, true),
    ("What it is not", false),
    (DONE_HERE, false),
    ("Generic over", true),
];
const PURPOSE: &str = "Purpose";
const STATE: &str = "State";
const ACTIONS: &str = "Actions";
const WORDS_TO_USE: &str = "Words to use";
const WORDS_TO_AVOID: &str = "Words to avoid";
const DONE_HERE: &str = "Done here and nowhere else";

/// What an entry says, as far as something here asks for it: the text holds the rest. Each section keeps its
/// Markdown, without the blank lines around it.
#[derive(Debug, Clone)]
pub struct Entry {
    /// The title, which is the concept's name.
    pub name: String,
    pub purpose: String,
    pub state: String,
    pub actions: String,
    pub words: Vec<Word>,
    pub avoided: Vec<Avoided>,
    pub done_here: String,
    /// The words of the whole text, in which a sentence is looked for.
    text: String,
}

/// A word or a phrase to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub word: String,
    /// What it means here, where the entry says so.
    pub meaning: Option<String>,
}

/// A word or a phrase to avoid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Avoided {
    pub word: String,
    /// What to say instead, when something replaces it.
    pub instead: Option<String>,
    /// A note on the replacement or, when nothing replaces the word, why it is avoided.
    pub note: Option<String>,
}

/// What is wrong with an entry, and at which line, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
}

/// The title of an entry, whatever else is wrong with it: the concept's name.
pub fn title(text: &str) -> Option<&str> {
    let (title, _) = outline(text.trim_start_matches('\u{feff}'));
    Some(title.heading).filter(|heading| !heading.is_empty())
}

/// The ranks, from 0, of the lines of an entry that head those below them.
pub fn heads(text: &str) -> Vec<usize> {
    let (title, sections) = outline(text.trim_start_matches('\u{feff}'));
    let headed = [title].into_iter().chain(sections).filter(|section| section.level > 0);
    headed.map(|section| section.line - 1).collect()
}

/// Whether a line of an entry decides to what the lines below it belong: the heading of a section, or a mark
/// that opens or closes a fenced block.
pub fn divides(line: &str) -> bool {
    heading(line).is_some_and(|(level, _)| level > 1) || fence_marks(line).is_some()
}

impl Entry {
    /// Reads an entry, or gives all that is wrong with it, in the order of its lines.
    pub fn read(text: &str) -> Result<Entry, Vec<Problem>> {
        let text = text.trim_start_matches('\u{feff}');
        let (title, sections) = outline(text);
        let mut problems = misplaced(&title, &sections);
        let section = |heading: &str| sections.iter().find(|section| section.is(heading));
        let words = bullets(section(WORDS_TO_USE), &mut problems, |bullet| match worded(bullet)? {
            (word, Some("")) => Err(format!(
                "\"{bullet}\" says nothing after its colon: write \"{word}: <meaning>\" or \"{word}\" alone"
            )),
            (word, meaning) => Ok(Word { word: word.to_owned(), meaning: meaning.map(str::to_owned) }),
        });
        let avoided = bullets(section(WORDS_TO_AVOID), &mut problems, avoided);
        if !problems.is_empty() {
            problems.sort_by_key(|problem| problem.line);
            return Err(problems);
        }
        let required = |heading: &str| section(heading).map(Section::text).unwrap_or_default();
        Ok(Entry {
            name: title.heading.to_owned(),
            purpose: required(PURPOSE),
            state: required(STATE),
            actions: required(ACTIONS),
            words,
            avoided,
            done_here: required(DONE_HERE),
            text: plain(text),
        })
    }

    /// Whether a sentence stands in the entry: its words, whole and one after the other, line
    /// breaks, emphasis and code marks aside.
    pub fn holds(&self, sentence: &str) -> bool {
        self.place(sentence).is_some()
    }

    /// How many sentences of the entry these quotations stand in. Each may be a part of one, which ends as
    /// `sentence::ends` says, or where a bullet or a heading begins.
    pub fn quoted<'q>(&self, quotations: impl Iterator<Item = &'q str>) -> usize {
        let last = |word: &&str| sentence::ends(word) || word.trim_matches(['-', '#']).is_empty();
        let before = |at: usize| self.text[..at].split_whitespace().filter(last).count();
        BTreeSet::from_iter(quotations.filter_map(|quotation| self.place(quotation)).map(before)).len()
    }

    /// Where a sentence begins in the words of the entry, if it stands there.
    fn place(&self, sentence: &str) -> Option<usize> {
        let sentence = plain(sentence);
        let whole = |at: &usize| {
            let before = self.text[..*at].chars().next_back();
            let after = self.text[at + sentence.len()..].chars().next();
            ![before, after].into_iter().flatten().any(char::is_alphanumeric)
        };
        self.text.match_indices(&sentence).map(|(at, _)| at).find(whole).filter(|_| !sentence.is_empty())
    }
}

/// A heading and the lines below it, up to the next heading.
struct Section<'t> {
    /// The number of `#`; 0 for what stands before every heading.
    level: usize,
    heading: &'t str,
    line: usize,
    body: Vec<Line<'t>>,
}

/// A line of a section, by its number, and whether it is of a fenced block.
#[derive(Clone, Copy)]
struct Line<'t> {
    number: usize,
    text: &'t str,
    fenced: bool,
}

impl Section<'_> {
    fn is(&self, heading: &str) -> bool {
        self.level == 2 && self.heading == heading
    }

    fn text(&self) -> String {
        let lines: Vec<&str> = self.body.iter().map(|line| line.text).collect();
        lines.join("\n").trim().to_owned()
    }
}

/// Cuts a text at its headings, but those in fenced blocks: its title, with what stands before the
/// first section, then its sections. The title of a text without one is of level 0.
fn outline(text: &str) -> (Section<'_>, Vec<Section<'_>>) {
    let mut title = Section { level: 0, heading: "", line: 1, body: Vec::new() };
    let mut sections: Vec<Section> = Vec::new();
    let mut fence: Option<&str> = None;
    for (line, content) in text.lines().enumerate().map(|(index, content)| (index + 1, content)) {
        let marks = fence_marks(content);
        match (fence, marks) {
            (None, Some(_)) => fence = marks,
            (Some(open), Some(close)) if close.starts_with(open) && content.trim() == close => fence = None,
            (None, None) => {
                if let Some((level, heading)) = heading(content) {
                    if level == 1 && title.level == 0 && sections.is_empty() {
                        title = Section { level, heading, line, ..title };
                    } else {
                        sections.push(Section { level, heading, line, body: Vec::new() });
                    }
                    continue;
                }
            }
            _ => {}
        }
        let fenced = fence.is_some() || marks.is_some();
        sections.last_mut().unwrap_or(&mut title).body.push(Line { number: line, text: content, fenced });
    }
    (title, sections)
}

/// The marks that open or close a fenced block, when a line begins with some.
fn fence_marks(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|mark| ['`', '~'].contains(mark))?;
    let marks = &line[..line.len() - line.trim_start_matches(mark).len()];
    // A span of code between three marks on one line opens nothing.
    (marks.len() >= 3 && !(mark == '`' && line[marks.len()..].contains(mark))).then_some(marks)
}

/// The level and the text of a heading. A line that is indented by four spaces is none.
fn heading(line: &str) -> Option<(usize, &str)> {
    let marks = line.trim_start_matches(' ');
    let text = marks.trim_start_matches('#');
    let level = marks.len() - text.len();
    let heads = line.len() - marks.len() < 4
        && (1..=6).contains(&level)
        && (text.trim().is_empty() || text.starts_with([' ', '\t']));
    heads.then_some((level, text.trim()))
}

/// What is wrong with the title and the headings: unknown, doubled, empty, missing or written as something else.
fn misplaced(title: &Section, sections: &[Section]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut found = |line: usize, message: String| problems.push(Problem { line, message });
    if title.heading.is_empty() {
        found(title.line, "no title: the first line is `# ` and the concept's name".into());
    }
    if let Some(line) = title.body.iter().find(|line| !line.text.trim().is_empty()) {
        found(line.number, "text before the first section: move it into the section that it belongs to".into());
    }
    // Such as `**State**`: it would pass for text of the section above it, and take with it all that it heads.
    let text = |line: &&Line| line.fenced || begun(line.text.trim_start()).is_some();
    let lines = sections.iter().flat_map(|section| &section.body).filter(|line| !text(line));
    let disguised = lines.filter_map(|line| {
        let bare = line.text.trim_matches(|c: char| c.is_whitespace() || ['#', '*', '_', ':'].contains(&c));
        let (known, _) = SECTIONS.iter().find(|(known, _)| bare.eq_ignore_ascii_case(known))?;
        Some((line.number, format!("`{}` is no heading: write `## {known}`", line.text.trim())))
    });
    disguised.for_each(|(line, message)| found(line, message));
    for (index, section) in sections.iter().enumerate() {
        let heading = section.heading;
        if !SECTIONS.iter().any(|(known, _)| section.is(known)) {
            let known = SECTIONS.map(|(known, _)| known).join(", ");
            let marks = "#".repeat(section.level);
            found(
                section.line,
                format!("no section of an entry is headed `{marks} {heading}`: after `## `, one of {known}"),
            );
        } else if let Some(first) = sections[..index].iter().find(|earlier| earlier.is(heading)) {
            found(section.line, format!("a second section \"{heading}\": the first is at line {}", first.line));
        } else if section.text().is_empty() {
            found(section.line, format!("nothing under \"{heading}\""));
        }
    }
    for (heading, _) in SECTIONS.iter().filter(|(_, optional)| !optional) {
        if !sections.iter().any(|section| section.is(heading)) {
            found(title.line, format!("no section \"{heading}\""));
        }
    }
    problems
}

/// What a line that begins a bullet says after its mark.
fn begun(line: &str) -> Option<&str> {
    line.strip_prefix(['-', '*']).filter(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
}

/// Reads each bullet of a section of words, marks and layout aside, and adds a problem for each that
/// does not read and for each line that is in none.
fn bullets<T>(
    section: Option<&Section>,
    problems: &mut Vec<Problem>,
    read: impl Fn(&str) -> Result<T, String>,
) -> Vec<T> {
    let mut bullets: Vec<(usize, String)> = Vec::new();
    let lines = section.map(|section| section.body.as_slice()).unwrap_or_default();
    for &Line { number, text, .. } in lines.iter().filter(|line| !line.text.trim().is_empty()) {
        let goes_on = text.starts_with([' ', '\t']) && begun(text.trim_start()).is_none();
        match (begun(text), bullets.last_mut()) {
            (Some(rest), _) => bullets.push((number, rest.to_owned())),
            (None, Some((_, bullet))) if goes_on => bullet.push_str(text),
            // What is wrong with a line is said once.
            _ if problems.iter().any(|problem| problem.line == number) => {}
            _ => {
                let message = "in no bullet of its own: each word has one, `- <word>`, at the start of its line";
                problems.push(Problem { line: number, message: message.into() });
            }
        }
    }
    let mut read_bullets = Vec::new();
    for (line, bullet) in bullets {
        let bullet = plain(&bullet);
        let word = if bullet.is_empty() { Err("a bullet without a word".into()) } else { read(&bullet) };
        match word {
            Ok(word) => read_bullets.push(word),
            Err(message) => problems.push(Problem { line, message }),
        }
    }
    read_bullets
}

/// The word of a bullet, and what the bullet says of it after its first colon. A sign that no name holds would be lost
/// where the word is looked for in one, and the word with it: `result, status` would be neither.
fn worded(bullet: &str) -> Result<(&str, Option<&str>), String> {
    let (word, said) = bullet.split_once(':').map_or((bullet, None), |(word, said)| (word.trim(), Some(said.trim())));
    if word.is_empty() {
        return Err(format!("\"{bullet}\" has no word before its colon"));
    }
    let characters: Vec<char> = word.trim_matches(['"', '“', '”']).chars().collect();
    let letter = |at: usize| characters.get(at).is_some_and(|c| c.is_alphanumeric());
    let inside = |at: usize| at > 0 && letter(at - 1) && letter(at + 1);
    let held = |(at, c): (usize, &char)| {
        c.is_alphanumeric() || *c == ' ' || (['-', '\'', '’', '.', '_'].contains(c) && inside(at))
    };
    match characters.iter().enumerate().find(|&sign| !held(sign)) {
        None => Ok((word, said)),
        // Quoted as Rust does, a sign that nobody sees shows its code.
        Some((_, sign)) => Err(format!(
            "\"{word}\" holds {:?} where no name can: write it as a name would, or give each word its own bullet, with \
             what to say of it after a colon",
            sign.to_string()
        )),
    }
}

/// A word to avoid, from the text of its bullet.
fn avoided(bullet: &str) -> Result<Avoided, String> {
    let (word, said) = worded(bullet)?;
    let word = word.to_owned();
    let Some(said) = said else { return Ok(Avoided { word, instead: None, note: None }) };
    let (instead, note) = match said.strip_prefix("say").filter(|rest| rest.is_empty() || rest.starts_with(' ')) {
        Some(rest) => match rest.split_once(',') {
            Some((instead, note)) => (Some(instead.trim()), Some(note.trim())),
            None => (Some(rest.trim()), None),
        },
        None => (None, Some(said)),
    };
    if [instead, note].contains(&Some("")) {
        return Err(format!(
            "\"{bullet}\" says nothing after its colon or its comma: write \"{word}: say <replacement>\", \
             \"{word}: <why>\" or \"{word}\" alone"
        ));
    }
    Ok(Avoided { word, instead: instead.map(str::to_owned), note: note.map(str::to_owned) })
}

/// The words of a text on one line, without its marks of emphasis and code. An underscore inside a
/// word belongs to it.
fn plain(text: &str) -> String {
    let words = text.split_whitespace().map(|word| {
        let characters: Vec<char> = word.chars().filter(|c| !['*', '`'].contains(c)).collect();
        let inside = |at: usize| {
            let beside = [at.checked_sub(1), Some(at + 1)].map(|beside| beside.and_then(|at| characters.get(at)));
            beside.into_iter().all(|c| c.is_some_and(|c| c.is_alphanumeric()))
        };
        let kept = characters.iter().enumerate().filter(|&(at, c)| *c != '_' || inside(at));
        kept.map(|(_, c)| *c).collect::<String>()
    });
    words.filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole entry that `docs/reference/entry.md` gives as its example.
    fn example() -> &'static str {
        let page = include_str!("../../docs/reference/entry.md");
        let (_, from) = page.split_once("```markdown\n").unwrap();
        from.split_once("```").unwrap().0
    }

    fn avoided(word: &str, instead: Option<&str>, note: Option<&str>) -> Avoided {
        Avoided { word: word.into(), instead: instead.map(Into::into), note: note.map(Into::into) }
    }

    fn word(word: &str, meaning: Option<&str>) -> Word {
        Word { word: word.into(), meaning: meaning.map(Into::into) }
    }

    /// The problems of a text, each as its line and its message.
    fn problems(text: &str) -> Vec<(usize, String)> {
        let problems = Entry::read(text).expect_err("the entry has a problem");
        problems.into_iter().map(|problem| (problem.line, problem.message)).collect()
    }

    /// The one problem of the example once a text in it is replaced, and the line, from 1, of the
    /// first place where the changed example holds `at`.
    fn problem(from: &str, to: &str, at: &str) -> (usize, String, usize) {
        assert!(example().contains(from), "the example holds {from:?}");
        let text = example().replacen(from, to, 1);
        let found = problems(&text);
        let [(line, message)] = found.as_slice() else { panic!("one problem: {found:#?}") };
        let place = text.lines().position(|line| line.contains(at)).expect("the place is in the text");
        (*line, message.clone(), place + 1)
    }

    #[test]
    fn a_title_is_read_whatever_is_wrong_with_the_rest() {
        for (text, name) in
            [("# Order\n\n## Porpoise\n", Some("Order")), ("## Purpose\n# Order\n", None), ("# \n", None)]
        {
            assert_eq!(title(text), name, "{text:?}");
        }
    }

    #[test]
    fn a_heading_alone_heads_the_lines_below_it() {
        let text = "\u{feff}# Shelf\n#1 is the first.\n ## State\n```sh\n# list the books\n```\n    # indented\n### Its books\n";
        assert_eq!(heads(text), [0, 2, 7]);
        assert_eq!(heads("A shelf.\n## State\n"), [1], "without a title");
    }

    #[test]
    fn the_example_of_the_reference_reads_whole() {
        let entry = Entry::read(example()).unwrap();
        for (section, says) in [
            (&entry.name, "Order"),
            (&entry.purpose, "Settle once what somebody buys"),
            (&entry.state, "- For each order: its items"),
            (&entry.actions, "- place (items): a new order for these items waits to be paid.\n- pay (order, payment)"),
            (&entry.done_here, "Deciding whether an order is paid."),
        ] {
            assert!(section.starts_with(says), "{section}");
        }
        assert_eq!(entry.words, [word("order", None), word("payment", None)]);
        let note = Some("once the order is paid");
        let words = [("purchase", "order", None), ("transaction", "payment", None), ("status", "payment", note)];
        assert_eq!(entry.avoided, words.map(|(word, instead, note)| avoided(word, Some(instead), note)));
    }

    #[test]
    fn the_entry_that_the_skill_shows_reads_whole() {
        let skill = include_str!("../../.claude/skills/concept-design/criteria.md");
        let shown = skill.split("```markdown\n").skip(1).filter_map(|rest| rest.split("\n```").next());
        let names: Vec<String> = shown.map(|entry| Entry::read(entry).unwrap().name).collect();
        assert_eq!(names, ["Order"]);
    }

    #[test]
    fn sections_come_in_any_order_and_three_may_be_left_out() {
        let text = "# Shelf\n## Done here and nowhere else\nd\n## What it is not\nn\n## Actions\na\n## State\ns\n\
                    ## Generic over\ng\n## Operational principle\no\n## Purpose\np\n";
        let entry = Entry::read(text).unwrap();
        assert_eq!((entry.purpose.as_str(), entry.done_here.as_str()), ("p", "d"));
        assert_eq!((entry.words, entry.avoided), (vec![], vec![]));
    }

    #[test]
    fn a_windows_checkout_reads_the_same() {
        let windows = format!("\u{feff}{}", example().replace('\n', "\r\n"));
        let entry = Entry::read(&windows).unwrap();
        assert_eq!(entry.avoided, Entry::read(example()).unwrap().avoided);
        assert!(entry.holds("An order is paid once."));
    }

    /// As `docs/reference/acceptance.md` says of the sentences that claims quote.
    #[test]
    fn a_sentence_counts_once_however_many_of_its_parts_are_quoted() {
        let entry = Entry::read(example()).unwrap();
        let parts = ["After an order is placed and paid for", "whoever asks later is told what was paid for it"];
        for (quotations, sentences) in [
            (&parts[..], 1),
            (&["An order is paid once", "An `order` is paid\nonce."], 1),
            (&["An order is paid once", parts[0]], 2),
            // A full stop ends none of these: a bullet begins, then a heading.
            (&["transaction: say payment", "purchase: say order"], 2),
            (&["say payment, once the order is paid", "What somebody is still choosing"], 2),
            (&["An order is paid twice.", ""], 0),
            (&[], 0),
        ] {
            assert_eq!(entry.quoted(quotations.iter().copied()), sentences, "{quotations:?}");
        }
    }

    #[test]
    fn a_word_to_use_may_say_what_it_means_here() {
        let bullets =
            "- payment: what was paid: by card,\n  by voucher or not yet\n- `late` order\n- **edge**:a column";
        let entry = Entry::read(&example().replacen("- payment", bullets, 1)).unwrap();
        let expected = [
            word("order", None),
            word("payment", Some("what was paid: by card, by voucher or not yet")),
            word("late order", None),
            word("edge", Some("a column")),
        ];
        assert_eq!(entry.words, expected);
    }

    #[test]
    fn a_word_to_avoid_has_a_replacement_a_reason_or_nothing() {
        let bullets = "- *piece* of `work`: say **order**\n- rule: a claim is to be broken,\n  not obeyed\n* layer\n- saying: sayings are none";
        let entry = Entry::read(&example().replace("- purchase: say order", bullets)).unwrap();
        let expected = [
            avoided("piece of work", Some("order"), None),
            avoided("rule", None, Some("a claim is to be broken, not obeyed")),
            avoided("layer", None, None),
            avoided("saying", None, Some("sayings are none")),
        ];
        assert_eq!(entry.avoided[..4], expected);
    }

    #[test]
    fn each_problem_of_a_heading_is_found_at_its_line() {
        for (from, to, at, said) in [
            ("## State", "## Status", "## Status", "`## Status`"),
            ("## State", "### State", "### State", "`### State`"),
        ] {
            let text = example().replacen(from, to, 1);
            let line = 1 + text.lines().position(|line| line == at).unwrap();
            let found = problems(&text);
            assert_eq!(found.len(), 2, "the heading, and the section that is missing: {found:#?}");
            assert_eq!(found[0], (1, "no section \"State\"".into()));
            assert!(found[1].0 == line && found[1].1.contains(said), "{found:#?}");
        }
        let (line, message, place) = problem("## Words to use", "## State\n\nAgain.\n\n## Words to use", "Again.");
        assert_eq!((line, message.contains("a second section \"State\"")), (place - 2, true), "{message}");
        let (line, message, place) = problem("Deciding whether an order is paid.", "", "## Done here");
        assert_eq!((line, message.as_str()), (place, "nothing under \"Done here and nowhere else\""));
        let (line, message, place) = problem("# Order\n", "# Order\n\nAn order.\n", "An order.");
        assert!(line == place && message.starts_with("text before the first section"), "{line}: {message}");
        for untitled in ["", "#\n"] {
            let (line, message, _) = problem("# Order\n", untitled, "## Purpose");
            assert!(line == 1 && message.starts_with("no title"), "{line}: {message}");
        }
    }

    #[test]
    fn each_bullet_that_does_not_read_is_found_at_its_line() {
        for (bullet, said) in [
            ("-", "without a word"),
            ("- : say order", "no word before its colon"),
            ("- result:", "says nothing"),
            ("- result: say", "says nothing"),
            ("- result: say payment,", "says nothing"),
            ("result", "in no bullet"),
            ("* result: say payment\nor ending", "in no bullet"),
            ("- ending: say payment\n  - result: say payment", "in no bullet"),
            ("- result, status: say payment", "holds \",\" where"),
            ("- result / status: say payment", "holds \"/\" where"),
            ("- I/O: say payment", "holds \"/\" where"),
            ("- result (say payment)", "holds \"(\" where"),
            ("- result -> payment", "holds \"-\" where"),
            ("- result - say payment", "holds \"-\" where"),
            ("- result -status: say payment", "holds \"-\" where"),
            ("- result- status: say payment", "holds \"-\" where"),
            ("- re\u{200b}sult: say payment", "holds \"\\u{200b}\" where"),
            ("- ...: say payment", "holds \".\" where"),
        ] {
            let (line, message, place) = problem("- purchase: say order", bullet, "- transaction: say payment");
            assert!(line == place - 1 && message.contains(said), "{bullet}: {line}: {message}");
        }
        for (bullet, said) in [("- payment:", "says nothing"), ("- : what was paid", "no word before its colon")] {
            let (line, message, place) = problem("- payment\n", &format!("{bullet}\n"), bullet);
            assert!(line == place && message.contains(said), "{bullet}: {line}: {message}");
        }
    }

    #[test]
    fn a_word_may_hold_what_stands_inside_one() {
        for word in ["left out", "sign-in", "reader's", "reader’s", "v1.2", "run_id", "\"result\"", "sql 2", "été"]
        {
            let entry = Entry::read(&example().replacen("- payment", &format!("- {word}"), 1));
            assert_eq!(entry.unwrap().words[1].word, word);
        }
    }

    #[test]
    fn the_name_of_a_section_alone_on_a_line_is_a_heading_written_wrong() {
        for (heading, written) in [
            ("## Words to avoid", "**Words to avoid**"),
            ("## Words to avoid", "##Words to avoid"),
            ("## Words to avoid", "__words to avoid:__"),
            ("## Words to avoid", "*Words to avoid*"),
            ("## Words to use", "Words to use\n------------"),
        ] {
            let text = example().replacen(heading, written, 1);
            let line = 1 + text.lines().position(|line| line == written.lines().next().unwrap()).unwrap();
            let name = heading.trim_start_matches("## ");
            let found = problems(&text);
            assert!(
                found.iter().any(|(at, said)| *at == line && said.contains(&format!("write `## {name}`"))),
                "{found:#?}"
            );
        }
        let (line, message, place) =
            problem("- purchase: say order", "**Generic over**\n- purchase: say order", "**Generic over**");
        assert_eq!((line, message.as_str()), (place, "`**Generic over**` is no heading: write `## Generic over`"));
        let fenced = example().replacen("- For each order", "```\n**State**\n##State\n```\n\n- For each order", 1);
        assert!(Entry::read(&fenced).unwrap().state.contains("**State**"));
        for (first, text) in
            [("- payment", "* state"), ("- For each order", "* state\n  * *actions*\n- For each order")]
        {
            let bulleted = example().replacen(first, text, 1);
            assert!(Entry::read(&bulleted).is_ok(), "a bullet may be the name of a section: {text}");
        }
        let said = example().replacen("An order is paid once.", "An order is paid once: that is its **state**.", 1);
        assert!(Entry::read(&said).is_ok(), "a sentence may hold the name of a section");
    }

    #[test]
    fn a_second_title_is_no_title() {
        let (line, message, place) = problem("# Order\n", "\n# Order\n# Launch\n", "# Launch");
        assert!(line == place && message.contains("`# Launch`"), "{line}: {message}");
        let found = problems(&format!("\n\n{}", example().replacen("## State", "", 1)));
        assert_eq!(found, [(3, "no section \"State\"".into())], "at the title's line");
    }

    #[test]
    fn all_that_is_wrong_is_given_at_once_in_the_order_of_the_lines() {
        let found = problems("Nothing yet.\n\n## Words to avoid\n\n- purchase:\n");
        let lines: Vec<usize> = found.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [1, 1, 1, 1, 1, 1, 1, 1, 5], "no title, a text astray, six sections, a bullet: {found:#?}");
    }

    #[test]
    fn a_heading_in_a_fenced_block_is_text() {
        for block in [
            "```sh\n## Not a section\n```",
            "~~~~\n~~~\n## Not a section\n```\n~~~~",
            "    ## Not a section",
            "```sh``` is no fence, and\n~~~\n## Not a section\n~~~",
        ] {
            let entry =
                Entry::read(&example().replacen("- For each order", &format!("{block}\n\n- For each order"), 1));
            assert!(entry.unwrap().state.contains("## Not a section"), "{block}");
        }
    }

    #[test]
    fn a_sentence_stands_by_its_words_whole() {
        let entry = Entry::read(
            &example().replace("An order is paid once.", "An **order**\nis paid `once`, _always_, in run_end."),
        )
        .unwrap();
        for sentence in [
            "An order is paid once",
            "*An order* is paid\n  once, always",
            "whoever asks later is told what was paid for it",
            "always, in",
            "run_end",
        ] {
            assert!(entry.holds(sentence), "{sentence}");
        }
        for sentence in [
            "",
            "order is paid on",
            "n order is paid once",
            "An order is paid twice",
            "an order is paid once",
            "runend",
        ] {
            assert!(!entry.holds(sentence), "{sentence}");
        }
    }
}
