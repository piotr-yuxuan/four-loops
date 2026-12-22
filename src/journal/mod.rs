//! The journal: what the tool did and what came of it, an event a line, with the owner's marks. The file and what
//! is shown of it are as `docs/reference/journal.md` gives them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// The journal's file, from the common folder of a git repository.
const FILE: &str = "four-loops/journal.jsonl";
/// The events that are listed at most, `remark asked` left out.
const LISTED: usize = 20;

/// Something that happened, or the owner's mark on it: one line of the file, its keys in the order of these fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    #[serde(flatten)]
    pub what: What,
    /// The session of a coding agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The subagent, when one did it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The absolute path of the project, in its worktree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    /// The path from the root, with `/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concept: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
}

/// What happened. The first word of each is the part of the tool by which the journal counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what")]
pub enum What {
    #[serde(rename = "remark given")]
    RemarkGiven,
    #[serde(rename = "remark asked")]
    RemarkAsked,
    #[serde(rename = "remark mended")]
    RemarkMended,
    #[serde(rename = "remark kept")]
    RemarkKept,
    #[serde(rename = "remark unanswered")]
    RemarkUnanswered,
    /// The edit on which it was given was never made.
    #[serde(rename = "remark dropped")]
    RemarkDropped,
    #[serde(rename = "word asked")]
    WordAsked,
    #[serde(rename = "claim broken")]
    ClaimBroken,
    #[serde(rename = "claim holds")]
    ClaimHolds,
    #[serde(rename = "question asked")]
    QuestionAsked,
    #[serde(rename = "question answered")]
    QuestionAnswered {
        choice: String,
        /// Whether the choice is the ending that was recommended; none when nothing was.
        #[serde(skip_serializing_if = "Option::is_none")]
        recommended: Option<bool>,
        /// Whether it took the place of another once the recommendation was shown.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        replaced: bool,
        /// Whether an agent recorded it, from what the owner said in conversation.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        relayed: bool,
        /// The claim whose break raised the question.
        #[serde(skip_serializing_if = "Option::is_none")]
        claim: Option<String>,
    },
    #[serde(rename = "question withdrawn")]
    QuestionWithdrawn,
    #[serde(rename = "entry proposed")]
    EntryProposed,
    #[serde(rename = "entry accepted")]
    EntryAccepted,
    #[serde(rename = "entry declined")]
    EntryDeclined,
    #[serde(rename = "wall crossed")]
    WallCrossed,
    #[serde(rename = "wall mended")]
    WallMended,
    /// The owner's judgement of the event of this number.
    #[serde(rename = "mark")]
    Mark { event: usize, mark: Mark },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Right,
    Wrong,
}

/// An event with its number, which never changes, and the last mark on it with the owner's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbered {
    pub number: usize,
    pub event: Event,
    pub mark: Option<(Mark, Option<String>)>,
}

/// The journal as it reads. Shown, it is what the owner reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Journal {
    /// In the order of the file, without the marks, which stand beside what they mark.
    pub events: Vec<Numbered>,
    /// How many lines do not read.
    pub unread: usize,
}

impl Event {
    /// An event of which nothing more is known, at a moment that the journal keeps to the second.
    pub fn new(at: OffsetDateTime, what: What) -> Event {
        let at = at.to_offset(time::UtcOffset::UTC).replace_nanosecond(0).expect("no nanosecond is one");
        let (session, agent, root, file, line) = (None, None, None, None, None);
        Event { at, what, session, agent, root, file, line, name: None, word: None, concept: None, said: None }
    }

    /// What an event is about: a name in a file, with the word that it holds, if any, and its concept. Two events on one
    /// remark, one claim or one import have the same.
    pub fn subject(&self) -> [Option<&str>; 4] {
        [&self.file, &self.concept, &self.name, &self.word].map(Option::as_deref)
    }
}

/// A remark that has no end yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open<'a> {
    /// How it was given.
    pub remark: &'a Event,
    /// Whether whoever was given it was asked about it since.
    pub asked: bool,
}

impl Open<'_> {
    /// Whether an event is about this remark, in the same place and by the same agent.
    pub fn is_of(&self, event: &Event) -> bool {
        let Event { root, session, agent, .. } = self.remark;
        self.remark.subject() == event.subject()
            && [root, session, agent] == [&event.root, &event.session, &event.agent]
    }
}

/// The remarks that have no end yet, in the order in which they were given. An end is that of a remark given in the
/// same place to the same agent; a reason may also come from another session. Given again before it has ended, a
/// remark is still one.
pub fn open(events: &[Numbered]) -> Vec<Open<'_>> {
    let mut open: Vec<Open> = Vec::new();
    for event in events.iter().map(|numbered| &numbered.event) {
        let same = |open: &Open| open.remark.root == event.root && open.remark.subject() == event.subject();
        let own = |open: &Open| open.is_of(event);
        let ended = match event.what {
            What::RemarkGiven if !open.iter().any(own) => {
                open.push(Open { remark: event, asked: false });
                None
            }
            What::RemarkAsked => {
                open.iter_mut().filter(|open| own(open)).for_each(|open| open.asked = true);
                None
            }
            What::RemarkMended | What::RemarkUnanswered | What::RemarkDropped => open.iter().position(own),
            What::RemarkKept => open.iter().position(own).or_else(|| open.iter().position(same)),
            _ => None,
        };
        ended.map(|at| open.remove(at));
    }
    open
}

impl fmt::Display for What {
    /// As the file writes it.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let written = serde_json::to_value(self).expect("an event serializes");
        f.write_str(written["what"].as_str().expect("`what` is a text"))
    }
}

/// Adds an event at the end of the journal that lies in a repository's common folder. The line goes in one write, so
/// that those of several processes never mix, its newline first, so that a line cut short stays alone.
pub fn append(folder: &Path, event: &Event) -> io::Result<()> {
    let file = folder.join(FILE);
    fs::create_dir_all(file.parent().expect("the file is in a folder"))?;
    let line = format!("\n{}", serde_json::to_string(event)?);
    let written = OpenOptions::new().append(true).create(true).open(file)?.write(line.as_bytes())?;
    if written < line.len() {
        return Err(io::Error::new(ErrorKind::WriteZero, "the line was cut short"));
    }
    Ok(())
}

/// Reads the journal that lies in a repository's common folder: an empty one when nothing was ever recorded.
pub fn read(folder: &Path) -> io::Result<Journal> {
    let text = match fs::read(folder.join(FILE)) {
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        text => text?,
    };
    let mut journal = Journal::default();
    let mut marks = HashMap::new();
    let lines = text.split(|byte| *byte == b'\n').filter(|line| !line.is_empty());
    for (number, line) in (1..).zip(lines) {
        match serde_json::from_slice(line) {
            Err(_) => journal.unread += 1,
            Ok(Event { what: What::Mark { event, mark }, said, .. }) => {
                marks.insert(event, (mark, said));
            }
            Ok(event) => journal.events.push(Numbered { number, event, mark: None }),
        }
    }
    for numbered in &mut journal.events {
        numbered.mark = marks.remove(&numbered.number);
    }
    Ok(journal)
}

/// What is said of a part of the tool, from every event.
type Counted = fn(&[Numbered]) -> String;

/// How the journal counts each part of the tool: the first word of its events, that word for several, and what is
/// said of them.
const PARTS: [(&str, &str, Counted); 6] = [
    ("remark", "remarks", |events| {
        let [given, dropped, mended, kept, unanswered] =
            [What::RemarkGiven, What::RemarkDropped, What::RemarkMended, What::RemarkKept, What::RemarkUnanswered]
                .map(|what| count(events, &what));
        // A remark on an edit that was never made counts for nothing.
        let (given, open) = (given.saturating_sub(dropped), open(events).len());
        format!("{given} given, {mended} mended, {kept} kept, {unanswered} unanswered, {open} open")
    }),
    ("word", "words", |events| format!("{} asked", count(events, &What::WordAsked))),
    ("claim", "claims", claims),
    ("question", "questions", questions),
    ("entry", "entries", |events| {
        let [proposed, accepted, declined] =
            [What::EntryProposed, What::EntryAccepted, What::EntryDeclined].map(|what| count(events, &what));
        format!("{proposed} proposed, {accepted} accepted, {declined} declined")
    }),
    ("wall", "walls", |events| {
        let (crossed, mended) = broke_and_mended(events, &What::WallCrossed, &What::WallMended);
        format!("{} crossed, {mended} mended", crossed.len())
    }),
];

fn count(events: &[Numbered], what: &What) -> usize {
    events.iter().filter(|numbered| numbered.event.what == *what).count()
}

/// What the journal counts: a line for each part of the tool, those that never spoke included.
pub fn counts(events: &[Numbered]) -> Vec<String> {
    let line = |(part, several, said): (&str, &str, Counted)| {
        let of = |numbered: &&Numbered| numbered.event.what.to_string().starts_with(part);
        let marks: Vec<Mark> =
            events.iter().filter(of).filter_map(|numbered| Some(numbered.mark.as_ref()?.0)).collect();
        let right = marks.iter().filter(|mark| **mark == Mark::Right).count();
        let marked = match marks.len() {
            0 => String::new(),
            all => format!("; you marked {all}: {right} right, {} wrong", all - right),
        };
        format!("{several}: {}{marked}", said(events))
    };
    PARTS.map(line).into()
}

/// The first line of each break of a claim, or of each crossing of an import, and how many of them were mended. Each
/// worktree has lines of its own: a break lasts from the first line that says so, until one says otherwise in any.
fn broke_and_mended<'a>(events: &'a [Numbered], wrong: &What, right: &What) -> (Vec<&'a Numbered>, usize) {
    let (mut unmended, mut broke, mut mended) = (HashSet::new(), Vec::new(), 0);
    for numbered in events {
        let (what, subject) = (&numbered.event.what, numbered.event.subject());
        if what == wrong && unmended.insert(subject) {
            broke.push(numbered);
        } else if what == right && unmended.remove(&subject) {
            mended += 1;
        }
    }
    (broke, mended)
}

/// The claims that broke and those that held again, and what came of each break: the answer to the question that the
/// claim raised, and an entry of the same concept accepted.
fn claims(events: &[Numbered]) -> String {
    let (broken, holding) = broke_and_mended(events, &What::ClaimBroken, &What::ClaimHolds);
    let followed = |by: fn(&Event, &Event) -> bool| {
        let since = |broken: &Numbered, later: &Numbered| {
            later.number > broken.number
                && later.event.concept == broken.event.concept
                && by(&broken.event, &later.event)
        };
        broken.iter().filter(|broken| events.iter().any(|later| since(broken, later))).count()
    };
    let answered = followed(|broken, later| match &later.what {
        What::QuestionAnswered { claim, .. } => claim.is_some() && *claim == broken.name,
        _ => false,
    });
    let accepted = followed(|_, later| later.what == What::EntryAccepted);
    let after = match broken.len() {
        0 => String::new(),
        _ => format!("; since they broke, {answered} had the question answered, {accepted} the entry accepted"),
    };
    format!("{} broken, {holding} holding again{after}", broken.len())
}

/// The questions, each by the last thing that happened to it, and how many of their answers took the recommendation.
fn questions(events: &[Numbered]) -> String {
    let mut last = BTreeMap::new();
    for Event { what, name, .. } in events.iter().map(|numbered| &numbered.event) {
        if matches!(what, What::QuestionAsked | What::QuestionAnswered { .. } | What::QuestionWithdrawn) {
            last.insert(name, what);
        }
    }
    let answers: Vec<(Option<bool>, bool)> = last
        .values()
        .filter_map(|what| match what {
            What::QuestionAnswered { recommended, replaced, .. } => Some((*recommended, *replaced)),
            _ => None,
        })
        .collect();
    let answered = answers.len();
    let withdrawn = last.values().filter(|what| ***what == What::QuestionWithdrawn).count();
    let open = last.len() - answered - withdrawn;
    let advised = answers.iter().filter(|(recommended, _)| recommended.is_some()).count();
    let took: Vec<bool> =
        answers.iter().filter(|(recommended, _)| *recommended == Some(true)).map(|(_, replaced)| *replaced).collect();
    let after = took.iter().filter(|replaced| **replaced).count();
    let share = match advised {
        0 => String::new(),
        _ => format!("; {} of {advised} took the recommendation, {after} after seeing it", took.len()),
    };
    format!("{} asked, {answered} answered, {withdrawn} withdrawn, {open} open{share}", last.len())
}

impl fmt::Display for Numbered {
    /// The event's line in the list, whatever ends of lines its texts hold.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Event { at, what, file, name, word, concept, .. } = &self.event;
        let at = at.format(&Rfc3339).map_err(|_| fmt::Error)?;
        let subject = match (name, word, concept) {
            // Without them, nobody can tell whether the remark was right.
            (Some(name), Some(word), Some(concept)) => &format!("{name} ({word}, {concept})"),
            _ => name.as_ref().or(word.as_ref()).or(concept.as_ref()).map_or("-", String::as_str),
        };
        let file = file.as_ref().map_or("-", String::as_str);
        let mut line = format!("{}  {at}  {what}  {}  {}", self.number, on_one_line(subject), on_one_line(file));
        if let Some((mark, words)) = &self.mark {
            line.push_str(match mark {
                Mark::Right => "  right",
                Mark::Wrong => "  wrong",
            });
            line.extend(words.iter().map(|words| format!(": {}", on_one_line(words))));
        }
        f.write_str(&line)
    }
}

fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl fmt::Display for Journal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (self.events.first(), self.events.len()) {
            (None, _) => f.write_str("no event yet")?,
            (Some(first), 1) => write!(f, "since {}: 1 event", first.event.at.date())?,
            (Some(first), events) => write!(f, "since {}: {events} events", first.event.at.date())?,
        }
        match self.unread {
            0 => {}
            1 => f.write_str("; not read: 1 line")?,
            unread => write!(f, "; not read: {unread} lines")?,
        }
        if self.events.is_empty() {
            return Ok(());
        }
        counts(&self.events).iter().try_for_each(|line| write!(f, "\n{line}"))?;
        // That a remark was asked about tells the owner nothing to judge, and would push the remarks out.
        let listed: Vec<&Numbered> =
            self.events.iter().filter(|numbered| numbered.event.what != What::RemarkAsked).collect();
        listed[listed.len().saturating_sub(LISTED)..].iter().try_for_each(|numbered| write!(f, "\n{numbered}"))
    }
}

#[cfg(test)]
mod tests;
