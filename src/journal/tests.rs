//! The expectations are those of `docs/reference/journal.md`, whose examples are read here as they stand.

use super::*;

const PAGE: &str = include_str!("../../docs/reference/journal.md");

/// The first block of the page in this language, without its last newline.
fn block(language: &str) -> &'static str {
    let (_, block) = PAGE.split_once(&format!("```{language}\n")).unwrap();
    block.split_once("\n```").unwrap().0
}

/// A folder whose journal holds this text.
fn holding(text: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("four-loops")).unwrap();
    fs::write(folder.path().join(FILE), text).unwrap();
    folder
}

fn text(folder: &Path) -> String {
    fs::read_to_string(folder.join("four-loops/journal.jsonl")).unwrap()
}

fn event(what: What) -> Event {
    Event::new(OffsetDateTime::parse("2026-12-22T14:03:11Z", &Rfc3339).unwrap(), what)
}

fn named(what: What, name: &str) -> Event {
    Event { name: Some(name.into()), concept: Some("Run".into()), ..event(what) }
}

fn answered(recommended: Option<bool>, replaced: bool, claim: Option<&str>) -> What {
    let claim = claim.map(str::to_owned);
    What::QuestionAnswered { choice: "1".into(), recommended, replaced, relayed: false, claim }
}

fn mark(event: usize, mark: Mark) -> Event {
    self::event(What::Mark { event, mark })
}

/// The journal in which these were recorded, one after another.
fn recorded(events: &[Event]) -> Journal {
    let folder = tempfile::tempdir().unwrap();
    events.iter().for_each(|event| append(folder.path(), event).unwrap());
    read(folder.path()).unwrap()
}

/// The line of a part of the tool among the counts.
fn line(journal: &Journal, part: &str) -> String {
    counts(&journal.events).into_iter().find(|line| line.starts_with(part)).unwrap()
}

#[test]
fn the_lines_of_the_page_show_what_the_page_shows() {
    let lines = block("json");
    let folder = holding(&format!("\n{lines}"));
    assert_eq!(read(folder.path()).unwrap().to_string(), block("text"));
}

#[test]
fn each_line_of_the_page_is_written_as_the_page_has_it() {
    let folder = tempfile::tempdir().unwrap();
    for line in block("json").lines() {
        append(folder.path(), &serde_json::from_str(line).unwrap()).unwrap();
    }
    assert_eq!(text(folder.path()), format!("\n{}", block("json")));
}

#[test]
fn each_value_of_what_reads_back_as_the_page_names_it() {
    let kinds = [
        (What::RemarkGiven, "remark given"),
        (What::RemarkAsked, "remark asked"),
        (What::RemarkMended, "remark mended"),
        (What::RemarkKept, "remark kept"),
        (What::RemarkUnanswered, "remark unanswered"),
        (What::RemarkDropped, "remark dropped"),
        (What::WordAsked, "word asked"),
        (What::ClaimBroken, "claim broken"),
        (What::ClaimHolds, "claim holds"),
        (What::QuestionAsked, "question asked"),
        (answered(Some(false), true, Some("EndsOnce")), "question answered"),
        (What::QuestionWithdrawn, "question withdrawn"),
        (What::EntryProposed, "entry proposed"),
        (What::EntryAccepted, "entry accepted"),
        (What::EntryDeclined, "entry declined"),
        (What::WallCrossed, "wall crossed"),
        (What::WallMended, "wall mended"),
    ];
    let (_, table) = PAGE.split_once("## What is recorded").unwrap();
    let table = table.split_once("### ").unwrap().0;
    let of_the_page = table.lines().filter_map(|line| line.strip_prefix("| `")?.split_once('`')).map(|(what, _)| what);
    let of_the_page: Vec<&str> = of_the_page.filter(|what| !["what", "mark"].contains(what)).collect();
    assert_eq!(kinds.each_ref().map(|(_, written)| *written).as_slice(), of_the_page);

    let folder = tempfile::tempdir().unwrap();
    let events = kinds.each_ref().map(|(what, _)| Event {
        session: Some("5f0c".into()),
        agent: Some("a1".into()),
        root: Some("/home/me/pictures".into()),
        file: Some("src/a \"b\".rs".into()),
        line: Some(12),
        word: Some("result".into()),
        said: Some("One line,\nthen another.".into()),
        ..named(what.clone(), "ImportResult")
    });
    events.iter().for_each(|event| append(folder.path(), event).unwrap());
    let journal = read(folder.path()).unwrap();
    assert_eq!(journal.unread, 0);
    assert_eq!(journal.events.iter().map(|numbered| &numbered.event).collect::<Vec<_>>(), Vec::from_iter(&events));
    for (line, (_, written)) in text(folder.path()).trim_start().lines().zip(&kinds) {
        assert!(line.starts_with(&format!(r#"{{"at":"2026-12-22T14:03:11Z","what":"{written}","#)), "{line}");
    }
}

#[test]
fn a_moment_is_kept_in_universal_time_to_the_second() {
    let event = Event::new(OffsetDateTime::parse("2026-12-23T00:30:15.987+02:00", &Rfc3339).unwrap(), What::WordAsked);
    assert_eq!(serde_json::to_string(&event).unwrap(), r#"{"at":"2026-12-22T22:30:15Z","what":"word asked"}"#);
}

#[test]
fn nothing_recorded_is_an_empty_journal() {
    let folder = tempfile::tempdir().unwrap();
    let journal = read(folder.path()).unwrap();
    assert_eq!(journal, Journal::default());
    assert_eq!(journal.to_string(), "no event yet");
    assert!(read(holding("").path()).unwrap().events.is_empty());
}

#[test]
fn a_line_cut_short_stays_alone_and_is_counted() {
    let whole = serde_json::to_string(&event(What::WordAsked)).unwrap();
    let folder = holding(&format!("\n{whole}\n{}", &whole[..20]));
    assert_eq!(
        read(folder.path()).unwrap().to_string().lines().next(),
        Some("since 2026-12-22: 1 event; not read: 1 line")
    );
    append(folder.path(), &event(What::ClaimHolds)).unwrap();
    append(folder.path(), &mark(3, Mark::Right)).unwrap();
    let journal = read(folder.path()).unwrap();
    assert_eq!(journal.unread, 1);
    let events: Vec<_> = journal.events.iter().map(|numbered| (numbered.number, &numbered.event.what)).collect();
    assert_eq!(events, [(1, &What::WordAsked), (3, &What::ClaimHolds)]);
    assert_eq!(journal.events[1].mark, Some((Mark::Right, None)));
}

#[test]
fn a_line_that_does_not_read_is_passed_over_and_stays() {
    let later = r#"{"at":"2026-12-22T14:03:11Z","what":"entry read","concept":"Run"}"#;
    let no_event = r#"{"at":"2026-12-22T14:03:11Z","what":"mark","mark":"right"}"#;
    let no_moment = r#"{"at":"yesterday","what":"word asked"}"#;
    let more = r#"{"at":"2026-12-22T14:03:11Z","what":"word asked","mood":"glad"}"#;
    let folder = holding(&format!("\n{later}\n{no_event}\n{no_moment}"));
    assert_eq!(read(folder.path()).unwrap().to_string(), "no event yet; not read: 3 lines");
    // What is not even text.
    let mut file = OpenOptions::new().append(true).open(folder.path().join(FILE)).unwrap();
    file.write_all(b"\n\xff\xfe\0").unwrap();
    file.write_all(format!("\n{more}").as_bytes()).unwrap();
    append(folder.path(), &event(What::ClaimHolds)).unwrap();
    let journal = read(folder.path()).unwrap();
    assert_eq!(journal.unread, 4);
    assert_eq!(journal.events.iter().map(|numbered| numbered.number).collect::<Vec<_>>(), [5, 6]);
    assert!(fs::read(folder.path().join(FILE)).unwrap().starts_with(format!("\n{later}\n").as_bytes()));
}

#[test]
fn the_last_mark_on_an_event_counts_and_no_number_moves() {
    let wrong = Event { said: Some("It is\nthe server's word.".into()), ..mark(1, Mark::Wrong) };
    let other = Event { agent: Some("a1".into()), ..event(What::RemarkGiven) };
    let mut events = vec![event(What::RemarkGiven), mark(1, Mark::Right), other, wrong, mark(2, Mark::Right)];
    let before = recorded(&events);
    events.extend([mark(99, Mark::Right), event(What::WordAsked), mark(3, Mark::Right)]);
    let after = recorded(&events);
    for journal in [&before, &after] {
        assert_eq!(journal.events[0].number, 1);
        assert_eq!(journal.events[0].mark, Some((Mark::Wrong, Some("It is\nthe server's word.".into()))));
        assert_eq!(journal.events[1].number, 3);
    }
    // A mark on a mark, 2, and one on no line, 99, count for nothing.
    assert_eq!(
        line(&before, "remarks"),
        "remarks: 2 given, 0 mended, 0 kept, 0 unanswered, 2 open; you marked 1: 0 right, 1 wrong"
    );
    assert_eq!(
        line(&after, "remarks"),
        "remarks: 2 given, 0 mended, 0 kept, 0 unanswered, 2 open; you marked 2: 1 right, 1 wrong"
    );
    assert_eq!(line(&after, "words"), "words: 1 asked");
    assert_eq!(
        after.events[0].to_string(),
        "1  2026-12-22T14:03:11Z  remark given  -  -  wrong: It is the server's word."
    );
    assert_eq!(after.events[1].to_string(), "3  2026-12-22T14:03:11Z  remark given  -  -  right");
}

#[test]
fn a_remark_is_open_until_it_ends() {
    let names = ["A", "B", "C", "D", "E", "F", "G"];
    let given = names.map(|name| named(What::RemarkGiven, name));
    let asked = ["C", "D"].map(|name| named(What::RemarkAsked, name));
    let ends = [What::RemarkMended, What::RemarkMended, What::RemarkKept, What::RemarkUnanswered];
    let ends: Vec<Event> = ends.into_iter().zip(names).map(|(what, name)| named(what, name)).collect();
    let all = [given.as_slice(), &asked, &ends].concat();
    assert_eq!(line(&recorded(&all), "remarks"), "remarks: 7 given, 2 mended, 1 kept, 1 unanswered, 3 open");
    let dropped = [all, vec![named(What::RemarkDropped, "E")]].concat();
    assert_eq!(line(&recorded(&dropped), "remarks"), "remarks: 6 given, 2 mended, 1 kept, 1 unanswered, 2 open");
}

#[test]
fn a_remark_given_again_before_it_has_ended_counts_once() {
    let given = named(What::RemarkGiven, "A");
    let elsewhere = Event { agent: Some("a1".into()), ..given.clone() };
    let mended = named(What::RemarkMended, "A");
    let mut events = vec![given.clone(), given.clone(), elsewhere, given.clone()];
    assert_eq!(line(&recorded(&events), "remarks"), "remarks: 2 given, 0 mended, 0 kept, 0 unanswered, 2 open");
    events.extend([mended, given]);
    assert_eq!(line(&recorded(&events), "remarks"), "remarks: 3 given, 1 mended, 0 kept, 0 unanswered, 2 open");
}

#[test]
fn an_end_is_that_of_the_same_remark_to_the_same_agent() {
    let given = |name: &str, session: &str, agent: Option<&str>, root: &str| Event {
        session: Some(session.into()),
        agent: agent.map(str::to_owned),
        root: Some(root.into()),
        ..named(What::RemarkGiven, name)
    };
    let remarks = [
        given("Result", "one", None, "/a"),
        given("Result", "two", None, "/a"),
        given("Result", "one", Some("a1"), "/a"),
        given("Result", "one", None, "/b"),
        given("Other", "one", None, "/a"),
    ];
    let then = |what: What, of: &Event| Event { what, ..of.clone() };
    let left = |more: &[Event]| -> Vec<(usize, bool)> {
        let journal = recorded(&[&remarks, more].concat());
        let at = |open: Open| (remarks.iter().position(|remark| remark == open.remark).unwrap(), open.asked);
        open(&journal.events).into_iter().map(at).collect()
    };
    assert_eq!(left(&[]), [(0, false), (1, false), (2, false), (3, false), (4, false)]);
    for (at, remark) in remarks.iter().enumerate() {
        let others = |asked| (0..5).filter(|other| *other != at).map(|other| (other, asked)).collect::<Vec<_>>();
        for what in [What::RemarkMended, What::RemarkKept, What::RemarkUnanswered, What::RemarkDropped] {
            assert_eq!(left(&[then(what.clone(), remark)]), others(false), "{what} {at}");
        }
        let mut asked = others(false);
        asked.insert(at, (at, true));
        assert_eq!(left(&[then(What::RemarkAsked, remark)]), asked, "{at}");
    }
    // A reason may come from a session that was given nothing; what became of a file, only from its own.
    let elsewhere = given("Other", "three", None, "/a");
    assert_eq!(left(&[then(What::RemarkKept, &elsewhere)]).len(), 4);
    assert_eq!(left(&[then(What::RemarkMended, &elsewhere)]).len(), 5);
    // Given again while the first has no end, it is not asked about again; after the first has ended, it is.
    let asked = then(What::RemarkAsked, &remarks[4]);
    assert_eq!(left(&[asked.clone(), remarks[4].clone()])[4..], [(4, true)]);
    let ended = then(What::RemarkUnanswered, &remarks[4]);
    assert_eq!(left(&[asked, ended, remarks[4].clone()])[4..], [(4, false)]);
}

#[test]
fn what_came_of_a_claim_is_what_followed_its_break() {
    let of = |concept: &str, event: Event| Event { concept: Some(concept.into()), ..event };
    let accepted = || of("Run", event(What::EntryAccepted));
    let answer = |claim| named(answered(None, false, claim), "an-id");
    let broken = || named(What::ClaimBroken, "EndsOnce");
    let said = |events: &[Event]| line(&recorded(events), "claims");
    assert_eq!(said(&[]), "claims: 0 broken, 0 holding again");
    // An answer and an acceptance that came before the break, or that are about something else.
    let elsewhere = [of("Page", accepted()), answer(Some("Other")), answer(None), of("Page", answer(Some("EndsOnce")))];
    let events = [vec![accepted(), answer(Some("EndsOnce")), broken()], elsewhere.to_vec()].concat();
    assert_eq!(
        said(&events),
        "claims: 1 broken, 0 holding again; since they broke, 0 had the question answered, 0 the entry accepted"
    );
    let events = [events, vec![answer(Some("EndsOnce")), named(What::ClaimHolds, "EndsOnce"), broken(), accepted()]];
    assert_eq!(
        said(&events.concat()),
        "claims: 2 broken, 1 holding again; since they broke, 1 had the question answered, 2 the entry accepted"
    );
}

#[test]
fn a_break_that_several_worktrees_find_counts_once() {
    let at = |root: &str, what| Event { root: Some(root.into()), ..named(what, "EndsOnce") };
    let broken = |root| at(root, What::ClaimBroken);
    let holds = |root| at(root, What::ClaimHolds);
    let elsewhere = Event { concept: Some("Page".into()), ..broken("/a") };
    let said = |events: &[Event]| line(&recorded(events), "claims").split(';').next().unwrap().to_owned();
    assert_eq!(said(&[broken("/a"), broken("/b"), broken("/c")]), "claims: 1 broken, 0 holding again");
    assert_eq!(said(&[broken("/a"), elsewhere]), "claims: 2 broken, 0 holding again");
    // Mended in one worktree, then in the others as they receive the change.
    let mended = [broken("/a"), broken("/b"), holds("/b"), holds("/a")];
    assert_eq!(said(&mended), "claims: 1 broken, 1 holding again");
    let again = [mended.as_slice(), &[broken("/c"), broken("/a")]].concat();
    assert_eq!(said(&again), "claims: 2 broken, 1 holding again");
    let crossed = [at("/a", What::WallCrossed), at("/b", What::WallCrossed), at("/b", What::WallMended)];
    assert_eq!(line(&recorded(&crossed), "walls"), "walls: 1 crossed, 1 mended");
}

#[test]
fn a_question_counts_once_by_the_last_thing_that_happened_to_it() {
    let asked = |id| named(What::QuestionAsked, id);
    let answer = |id, recommended, replaced| named(answered(recommended, replaced, None), id);
    let mut events = vec![asked("a"), asked("b"), asked("c"), asked("d"), asked("e")];
    assert_eq!(line(&recorded(&events), "questions"), "questions: 5 asked, 0 answered, 0 withdrawn, 5 open");
    events.extend([answer("a", None, false), answer("b", Some(false), false), named(What::QuestionWithdrawn, "c")]);
    assert_eq!(
        line(&recorded(&events), "questions"),
        "questions: 5 asked, 2 answered, 1 withdrawn, 2 open; 0 of 1 took the recommendation, 0 after seeing it"
    );
    events.extend([answer("b", Some(true), true), answer("d", Some(true), false)]);
    assert_eq!(
        line(&recorded(&events), "questions"),
        "questions: 5 asked, 3 answered, 1 withdrawn, 1 open; 2 of 2 took the recommendation, 1 after seeing it"
    );
}

#[test]
fn entries_and_walls_are_counted_by_what_happened() {
    let whats = [
        What::EntryProposed,
        What::EntryProposed,
        What::EntryProposed,
        What::EntryAccepted,
        What::EntryAccepted,
        What::EntryDeclined,
    ];
    let import = |what, name: &str, file: &str| Event { file: Some(file.into()), ..named(what, name) };
    let walls = [
        import(What::WallCrossed, "run::Outcome", "src/a.rs"),
        import(What::WallCrossed, "run::Outcome", "src/b.rs"),
        import(What::WallCrossed, "run::Input", "src/b.rs"),
        import(What::WallMended, "run::Outcome", "src/a.rs"),
    ];
    let journal = recorded(&[whats.map(event).as_slice(), &walls].concat());
    assert_eq!(line(&journal, "entries"), "entries: 3 proposed, 2 accepted, 1 declined");
    assert_eq!(line(&journal, "walls"), "walls: 3 crossed, 1 mended");
}

#[test]
fn the_last_twenty_events_are_listed() {
    let word = |at: usize| Event { word: Some(format!("word {at}")), ..event(What::WordAsked) };
    let journal = recorded(&(1..=23).map(word).collect::<Vec<_>>());
    let shown = journal.to_string();
    let listed: Vec<&str> = shown.lines().skip(7).collect();
    assert_eq!(shown.lines().next(), Some("since 2026-12-22: 23 events"));
    assert_eq!(listed.len(), 20);
    assert_eq!(listed[0], "4  2026-12-22T14:03:11Z  word asked  word 4  -");
    assert_eq!(listed[19], "23  2026-12-22T14:03:11Z  word asked  word 23  -");
}

/// Fifteen remarks that an agent was asked about, and left without an answer.
#[test]
fn the_list_leaves_out_that_a_remark_was_asked_about() {
    let what = [What::RemarkGiven, What::RemarkAsked, What::RemarkUnanswered];
    let remark =
        |what: &What, at: usize| Event { word: Some("job".into()), ..named(what.clone(), &format!("Job{at}")) };
    let events: Vec<Event> = what.iter().flat_map(|what| (1..=15).map(|at| remark(what, at))).collect();
    let shown = recorded(&events).to_string();
    let listed: Vec<&str> = shown.lines().skip(7).collect();
    assert_eq!(shown.lines().next(), Some("since 2026-12-22: 45 events"));
    assert_eq!(listed.len(), 20);
    assert_eq!(listed[0], "11  2026-12-22T14:03:11Z  remark given  Job11 (job, Run)  -");
    assert_eq!(listed[5], "31  2026-12-22T14:03:11Z  remark unanswered  Job1 (job, Run)  -");
}

#[test]
fn two_that_append_at_once_lose_no_line() {
    const EACH: usize = 1000;
    let folder = tempfile::tempdir().unwrap();
    // A line longer than a page of memory, which a write in two halves would mix with another.
    let said = "x".repeat(6000);
    std::thread::scope(|scope| {
        for name in ["one", "other"] {
            let event = Event { said: Some(said.clone()), ..named(What::RemarkGiven, name) };
            let folder = folder.path();
            scope.spawn(move || (0..EACH).for_each(|_| append(folder, &event).unwrap()));
        }
    });
    let journal = read(folder.path()).unwrap();
    assert_eq!((journal.events.len(), journal.unread), (2 * EACH, 0));
    let ones = journal.events.iter().filter(|numbered| numbered.event.name.as_deref() == Some("one"));
    assert_eq!(ones.count(), EACH);
    assert!(journal.events.iter().zip(1..).all(|(numbered, number)| numbered.number == number));
}

#[test]
fn a_journal_that_cannot_be_written_or_read_says_so() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("four-loops"), "a file in the folder's place").unwrap();
    assert!(append(folder.path(), &event(What::WordAsked)).is_err());
    assert!(read(folder.path()).is_err(), "it is not an empty one");
}
