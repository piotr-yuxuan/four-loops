//! What is expected here comes from `docs/reference/advice.md`, whose examples are held word for word.

use super::*;
use crate::shared::source::Language;

const PAGE: &str = include_str!("../../docs/reference/advice.md");

fn words_of(list: &[&str]) -> Vec<(String, Option<String>)> {
    list.iter().map(|word| ((*word).to_owned(), None)).collect()
}

/// *Run*, as the page of the entry gives it, and beside it *Importing*, *Claim* and *Wall*.
fn items() -> Vec<Item> {
    let avoid = |word: &str, instead: Option<&str>, note: Option<&str>| {
        (word.to_owned(), instead.map(str::to_owned), note.map(str::to_owned))
    };
    let item = |name: &str, purpose: &str, words: &[&str], avoided: Vec<_>, text: &str| Item {
        name: name.into(),
        folder: format!("src/{}", name.to_lowercase()),
        purpose: purpose.into(),
        words: words_of(words),
        avoided,
        text: text.into(),
        proposed: None,
    };
    vec![
        item(
            "Run",
            "Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.",
            &["run", "outcome"],
            vec![
                avoid("result", Some("outcome"), None),
                avoid("job", Some("run"), None),
                avoid("status", Some("outcome"), Some("once the run has ended")),
            ],
            "- For each run: its work, when it started and, once it has ended, its outcome.\n\
             - start (work): a new run of this work begins.\n\
             - finish (run, outcome): the run ends with this outcome.",
        ),
        item(
            "Importing",
            "Bring the owner's pictures in.\nEach once.",
            &["picture"],
            vec![],
            "- For each session, its pictures.\n- bring (session).",
        ),
        item(
            "Claim",
            "Find where a definition is at odds with itself.",
            &["claim"],
            vec![avoid("rule", None, Some("a claim is to be broken, not obeyed")), avoid("photo", None, None)],
            "- The verdict on each.",
        ),
        item("Wall", "Give each concept one place.", &[], vec![avoid("layer", None, None)], "- The folders."),
    ]
}

fn edited<'a>(file: &'a str, place: Place<'a>) -> Edited<'a> {
    Edited { file, syncs: "src/syncs", shared: "src/shared", place }
}

/// The lines told of an edit that brings this text into an empty file.
fn told(file: &str, place: Place, text: &str) -> Vec<String> {
    let added = Language::of(Path::new(file)).unwrap().added("", text);
    advise(&items(), edited(file, place), &added).to_string().lines().map(str::to_owned).collect()
}

/// Whether the page gives this text as an example.
fn on_the_page(text: &str) -> bool {
    PAGE.contains(&format!("```text\n{text}\n```\n"))
}

#[test]
fn a_name_with_a_word_to_avoid_is_told_its_meaning() {
    for (name, remark) in [
        (
            "RunStatus",
            "*Run* avoids *status* and says *outcome*, once the run has ended: carry out a piece of work and \
                        say how it ended, so that nobody has to guess whether it was done (src/run/).",
        ),
        (
            "AllRules",
            "*Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: find where a definition is at \
                      odds with itself (src/claim/).",
        ),
        ("Layer", "*Wall* avoids *layer*; *Wall*: give each concept one place (src/wall/)."),
    ] {
        // Wherever the file lies, the item's own folder included.
        let folders = [Place::Item("Run"), Place::Item("Claim"), Place::Synchronizations, Place::Shared];
        for place in folders.into_iter().chain([Place::Elsewhere]) {
            let given = told("src/a.rs", place, &format!("struct {name};\n"));
            let whole = format!("`{name}` (src/a.rs): {remark} Keep the name only if it means something else here.");
            assert_eq!(given[0], whole, "{place:?}");
            assert_eq!(given.iter().filter(|line| line.contains("avoids")).count(), 1);
        }
    }
}

#[test]
fn a_word_owned_elsewhere_is_told_outside_its_folder() {
    // Alone in its type, the name shares one word with Run, too few to show it as near.
    for (file, place) in [("src/importing/session.rs", Place::Item("Importing")), ("src/main.rs", Place::Elsewhere)] {
        let given = told(file, place, "struct ImportOutcome;\n");
        assert_eq!(given.len(), 1, "{given:?}");
        assert!(on_the_page(&given[0].replace(file, "src/importing/session.py")), "{given:?}");
    }
    let given = told("src/main.rs", Place::Elsewhere, "mod walls {}\n");
    let own = "`walls` (src/main.rs) holds the name of the concept *Wall*: give each concept one place (src/wall/). If";
    assert!(given[0].starts_with(own), "{given:?}");
    // Its name may be among its words to use, in whatever case.
    let given = told("src/main.rs", Place::Elsewhere, "struct Runs;\n");
    assert!(given[0].starts_with("`Runs` (src/main.rs) holds the name of the concept *Run*: carry"), "{given:?}");
}

#[test]
fn a_python_name_is_told_its_meaning_too() {
    let place = Place::Item("Importing");
    let text = "@dataclass\nclass ImportResult:\n    ended: str\n    status: str\n    errors: list\n";
    let given = told("src/importing/session.py", place, text);
    assert_eq!(given.len(), 2, "{given:?}");
    assert!(given.iter().all(|line| on_the_page(line)), "{given:?}");
    let rust = told("src/importing/session.rs", place, "struct ImportResult { ended: u8, status: u8, errors: u8 }\n");
    assert_eq!(rust.join("\n").replace(".rs)", ".py)"), given.join("\n"));
}

#[test]
fn a_new_files_name_is_told() {
    let name = Name::of(Path::new("src/importing/job.py")).unwrap();
    let given = remarks(&items(), edited("src/importing/job.py", Place::Item("Importing")), &[name]);
    assert_eq!(given.len(), 1);
    assert!(given[0].to_string().starts_with("`job` (src/importing/job.py): *Run* avoids *job* and says *run*: carry"));
    assert_eq!((given[0].item.as_str(), given[0].word.as_str(), given[0].avoided), ("Run", "job", true));
}

#[test]
fn the_meaning_is_the_words_own_where_its_bullet_gives_one() {
    let mut items = items();
    items[0].words[1].1 = Some("how a run ended, which is final".into());
    let said = |phrase: &str| asked(&items, phrase)[0].to_string();
    assert_eq!(said("outcomes"), "*Run* (src/run/) owns *outcome*: how a run ended, which is final");
    // What is said instead of a word to avoid has the meaning.
    assert_eq!(said("result"), "*Run* (src/run/) avoids *result*, says *outcome*: how a run ended, which is final");
    assert!(said("job").ends_with(
        " says *run*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done"
    ));
}

#[test]
fn an_owned_word_in_its_own_folder_is_silent() {
    let text = "struct Outcome;\nmod run {}\n";
    assert!(told("src/run/mod.rs", Place::Item("Run"), text).is_empty());
    assert_eq!(told("src/importing/mod.rs", Place::Item("Importing"), text).len(), 2);
}

#[test]
fn an_owned_word_in_a_synchronization_is_silent() {
    assert!(told("src/syncs/run_ended.rs", Place::Synchronizations, "struct Outcome;\n").is_empty());
}

#[test]
fn an_owned_word_among_the_shared_values_is_silent() {
    assert!(told("src/shared/ids.rs", Place::Shared, "struct RunId;\n").is_empty());
}

#[test]
fn the_module_of_a_concepts_folder_is_silent() {
    // *Claim* avoids the word, and the folder of a concept is named so all the same.
    let mut items = items();
    items[1].folder = "src/photo".into();
    let folders = [
        ("src/photo/mod.rs", Place::Item("Importing")),
        ("src/photo/__init__.py", Place::Item("Importing")),
        ("src/photo.rs", Place::Item("Importing")),
    ];
    for (file, place) in folders {
        let name = Name::of(Path::new(file)).unwrap();
        assert!(remarks(&items, edited(file, place), std::slice::from_ref(&name)).is_empty(), "{file}");
        let below = remarks(&items, edited("src/run/photo.rs", Place::Item("Run")), &[name]);
        assert_eq!(below.len(), 1, "a file that only shares the name");
    }
    // Nor is the folder of the shared values told that a concept avoids its name.
    items[3].avoided.push(("shared".into(), None, None));
    let name = Name::of(Path::new("src/shared/mod.rs")).unwrap();
    assert!(remarks(&items, edited("src/shared/mod.rs", Place::Shared), &[name]).is_empty());
}

#[test]
fn code_beside_its_folder_is_silent() {
    // `src/run.rs` lies in Run's place: the synchronization says so, as the walls read it.
    assert!(told("src/run.rs", Place::Item("Run"), "struct Outcome;\n").is_empty());
}

#[test]
fn a_word_that_no_entry_knows_is_silent() {
    let advice = advise(&items(), edited("src/a.rs", Place::Elsewhere), &Language::Rust.names("struct Resulting;\n"));
    assert!(advice.is_silent(), "{advice}");
    assert_eq!(advice.to_string(), "");
}

#[test]
fn a_word_to_avoid_that_an_entry_uses_itself_is_told() {
    let mut items = items();
    items[1].text.push_str("\n- The layers of each picture.");
    items[1].purpose = "Bring each layer in.".into();
    let given = remarks(&items, edited("src/a.rs", Place::Elsewhere), &Language::Rust.names("struct Layer;\n"));
    assert_eq!(given.iter().map(|remark| remark.word.as_str()).collect::<Vec<_>>(), ["layer"]);
}

#[test]
fn the_name_of_a_function_is_silent() {
    let text = "fn run_result() {}\nfn outcome() {}\n";
    assert!(told("src/a.rs", Place::Elsewhere, text).is_empty());
    assert!(told("src/a.py", Place::Elsewhere, "def run_result(): pass\n").is_empty());
    // It does not hide a type of the same words.
    let added = Language::Rust.names("fn layer() {}\nstruct Layer;\n");
    let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added);
    assert_eq!(given.iter().map(|remark| remark.name.as_str()).collect::<Vec<_>>(), ["Layer"]);
}

#[test]
fn a_name_that_an_edit_moves_is_silent() {
    let added = Language::Rust.added("struct JobResult;\nfn a() {}\n", "fn a() {}\nstruct JobResult;\n");
    assert!(advise(&items(), edited("src/a.rs", Place::Elsewhere), &added).is_silent());
}

#[test]
fn tests_locals_and_a_traits_members_are_silent() {
    let text = "impl Work for A { fn result(&self) { let job = 1; struct Status; } }\n\
                #[cfg(test)]\nmod tests { struct Result; }\n#[cfg(test)]\nstruct Job;\n";
    assert!(told("src/a.rs", Place::Elsewhere, text).is_empty());
}

#[test]
fn three_remarks_at_most_the_avoided_words_first() {
    let text = "struct Outcome;\nstruct Layer;\nstruct RunResult;\nstruct Rule;\nstruct Job;\n";
    let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &Language::Rust.names(text));
    let named: Vec<&str> = given.iter().map(|remark| remark.name.as_str()).collect();
    assert_eq!(named, ["Layer", "RunResult", "Rule"]);
    let text = "struct Outcome;\nstruct Layer;\n";
    let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &Language::Rust.names(text));
    assert_eq!(given.iter().map(|remark| remark.avoided).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn names_of_the_same_words_are_told_once() {
    let mut added = Language::Rust.names("struct Layer;\nmod layer {}\n");
    added.insert(0, Name::of(Path::new("src/layer.rs")).unwrap());
    let given = remarks(&items(), edited("src/layer.rs", Place::Elsewhere), &added);
    assert_eq!(given.iter().map(|remark| remark.name.as_str()).collect::<Vec<_>>(), ["layer"]);
    // A module in the plural that holds its type in the singular, or the other way round.
    for (module, name) in [("layers", "Layer"), ("layer", "Layers"), ("run_statuses", "RunStatus")] {
        let added = Language::Rust.names(&format!("mod {module} {{}}\nstruct {name};\n"));
        let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added);
        assert_eq!(given.iter().map(|remark| remark.name.as_str()).collect::<Vec<_>>(), [module]);
    }
    let added = Language::Rust.names("struct Layer;\nstruct WallLayer;\nstruct LayerWall;\n");
    assert_eq!(remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added).len(), 3, "other words, other names");
}

#[test]
fn a_new_type_is_shown_its_nearest_entries() {
    let given = told("src/a.rs", Place::Elsewhere, "enum Ended { Work, Session, Picture, Bring }\n");
    let near = "`Ended` is a new type; the concepts nearest to it: *Importing* (src/importing/): bring the owner's pictures in; *Run* \
                (src/run/): carry out a piece of work and say how it ended, so that nobody has to guess whether it was \
                done. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.";
    assert_eq!(given, [near]);
    // The concept in whose folder the type lies is not shown, and a function is no type.
    let inside = told("src/importing/a.rs", Place::Item("Importing"), "enum Ended { Work, Session, Picture }\n");
    assert!(inside[0].contains("nearest to it: *Run*") && !inside[0].contains("*Importing*"), "{inside:?}");
    assert!(told("src/a.rs", Place::Elsewhere, "fn work_ended() {}\n").is_empty());
}

#[test]
fn one_shared_word_shows_no_entry() {
    let shown = |text: &str| nearest(&items(), Place::Elsewhere, &Language::Rust.names(text)[0]).len();
    assert_eq!(shown("struct Work { done: u8 }\n"), 0);
    assert_eq!(shown("struct Work { work: u8, works: u8 }\n"), 0, "the same word again");
    assert_eq!(shown("struct Work { ended: u8 }\n"), 1);
}

#[test]
fn a_purpose_is_given_once_in_an_answer() {
    let attempt = "struct Attempt { work: u8, ended: u8 }\n";
    let given = told("src/a.rs", Place::Elsewhere, attempt);
    assert!(given.len() == 1 && on_the_page(&given[0]), "{given:?}");
    let given = told("src/a.rs", Place::Elsewhere, &format!("{attempt}struct Piece {{ work: u8, started: u8 }}\n"));
    let purposes = |lines: &[String]| lines.iter().filter(|line| line.contains("carry out")).count();
    assert_eq!((given.len(), purposes(&given)), (2, 1), "{given:?}");
    // A remark that gives the word's own meaning has not given the purpose.
    let mut items = items();
    items[0].words[1].1 = Some("how a run ended, which is final".into());
    let added = Language::Rust.names("struct AttemptResult { work: u8, ended: u8 }\n");
    let given = advise(&items, edited("src/a.rs", Place::Elsewhere), &added).to_string();
    assert!(given.contains("nearest to it: *Run* (src/run/): carry out"), "{given}");
}

#[test]
fn a_word_that_three_entries_hold_brings_none_nearer() {
    let mut items = items();
    let added = &Language::Rust.names("struct Work { ended: u8 }\n")[0];
    items[1].text.push_str(" work");
    assert_eq!(nearest(&items, Place::Elsewhere, added).len(), 1);
    items[2].text.push_str(" works");
    assert!(nearest(&items, Place::Elsewhere, added).is_empty());
}

#[test]
fn three_entries_and_three_types_are_shown_at_most() {
    let item = |(name, text): (&str, &str)| Item { name: name.into(), text: text.into(), ..items()[3].clone() };
    let items = [("Run", "red fox"), ("Loan", "old oak"), ("Shelf", "wet mud"), ("Book", "big sky, old")].map(item);
    let types: Vec<String> = (1..=4).map(|at| format!("enum T{at} {{ BigSky, OldOak, RedFox, WetMud }}\n")).collect();
    let added = Language::Rust.names(&types.concat());
    let near = nearest(&items, Place::Elsewhere, &added[0]);
    // The nearest first, then in the order of the entries.
    assert_eq!(near.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["Book", "Run", "Loan"]);
    let advice = advise(&items, edited("src/a.rs", Place::Elsewhere), &added).to_string();
    assert_eq!(advice.lines().count(), 3, "{advice}");
}

/// The lines of an answer on the names that these files hold.
fn answered(phrase: &str, files: &[(&str, Option<&str>, &str)]) -> Vec<String> {
    let holders: Vec<Holder> = files
        .iter()
        .flat_map(|(file, item, text)| {
            let names = Language::of(Path::new(file)).unwrap().names(text).into_iter();
            names.map(|name| Holder { file: (*file).into(), item: item.map(str::to_owned), name })
        })
        .collect();
    answer(&items(), phrase, &holders).lines().map(str::to_owned).collect()
}

#[test]
fn asking_a_word_that_a_concept_owns_gives_its_meaning() {
    let given = answered("outcome", &[]);
    assert_eq!(given.len(), 1);
    assert!(PAGE.contains(&format!("\n{}\n```\n", given[0])), "{given:?}");
    assert!(answered("Walls", &[])[0].starts_with("*Wall* (src/wall/) owns *Wall*: give each concept one place"));
}

#[test]
fn asking_a_word_to_avoid_gives_what_to_say() {
    let given = answered("result", &[]);
    assert_eq!(given.len(), 1);
    assert!(PAGE.contains(&format!("```text\n{}\n", given[0])), "{given:?}");
    let status = &answered("run status", &[])[0];
    assert!(status.starts_with("*Run* (src/run/) avoids *status*, says *outcome*, once the run has ended: carry"));
    let rule = "*Claim* (src/claim/) avoids *rule*: a claim is to be broken, not obeyed; *Claim*: find where";
    assert!(answered("rule", &[])[0].starts_with(rule));
}

#[test]
fn asking_gives_the_names_that_hold_the_word() {
    let run = format!("{}struct Outcome;\n", "\n".repeat(11));
    let mut files = vec![
        ("src/run/mod.rs", Some("Run"), run.as_str()),
        ("src/report.py", None, "\n\ndef outcome_of(): pass\ndef other(): pass\n"),
    ];
    let given = answered("outcome", &files);
    let expected = "names that hold it (methods and constants are not read):\nsrc/run/mod.rs:12: Outcome (struct, in Run)\nsrc/report.py:3: outcome_of (function)";
    assert_eq!(given[1..].join("\n"), expected);
    assert!(PAGE.contains(&format!("```text\n{expected}\nand 14 more\n```")));
    // A name is no meaning: the names alone are given of a word that no concept holds.
    assert_eq!(
        answered("other", &files)[..],
        ["names that hold it (methods and constants are not read):", "src/report.py:4: other (function)"]
    );
    // Twenty are shown at most: these, two of them above, are all that there are.
    let twenty: String = (0..18).map(|at| format!("fn outcome_{at}() {{}}\n")).collect();
    files.push(("src/many.rs", None, &twenty));
    let given = answered("outcome", &files);
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20, "src/many.rs:18: outcome_17 (function)"));
    files.pop();
    let many: String = (0..32).map(|at| format!("fn outcome_{at}() {{}}\n")).collect();
    files.push(("src/many.rs", None, &many));
    let given = answered("outcome", &files);
    assert_eq!(answered("outcomes", &files), given, "the word may be asked in the plural");
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20 + 1, "and 14 more"));
    // Twenty are all shown, and none are more.
    let twenty: String = (0..20).map(|at| format!("fn outcome_{at}() {{}}\n")).collect();
    let given = answered("outcome", &[("src/twenty.rs", None, &twenty)]);
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20, "src/twenty.rs:20: outcome_19 (function)"));
}

#[test]
fn asking_an_unknown_word_gives_the_nearest_entries() {
    let given = answered("schedule of work", &[]);
    assert!(on_the_page(&given.join("\n")), "{given:?}");
    assert_eq!(answered("zebra", &[]), ["no concept and no name holds *zebra* (methods and constants are not read)"]);
}

/// The items of a history of the replay, from its entries.
fn replayed(entries: &str) -> Vec<Item> {
    let table: toml::Table = entries.parse().unwrap();
    let text = |value: &toml::Value| value.as_str().unwrap().to_owned();
    let bullets = |value: &toml::Value| -> Vec<Vec<String>> {
        let bullets = value.as_array().unwrap().iter();
        bullets.map(|bullet| bullet.as_array().unwrap().iter().map(text).collect()).collect()
    };
    let said = |bullet: &[String], at: usize| bullet.get(at).filter(|said| !said.is_empty()).cloned();
    let item = |item: &toml::Value| Item {
        name: text(&item["name"]),
        folder: text(&item["folder"]),
        purpose: text(&item["purpose"]),
        words: bullets(&item["words"]).iter().map(|word| (word[0].clone(), said(word, 1))).collect(),
        avoided: bullets(&item["avoided"]).iter().map(|word| (word[0].clone(), said(word, 1), said(word, 2))).collect(),
        text: text(&item["text"]),
        proposed: None,
    };
    table["item"].as_array().unwrap().iter().map(item).collect()
}

/// Every name that two real histories added, each with the judgement of whoever read what is told of it: the
/// head of `tests/fixtures/advice/names.tsv` says how.
#[test]
fn the_remarks_on_two_real_histories_are_judged() {
    let histories = [
        ("four-loops", include_str!("../../tests/fixtures/advice/four-loops.toml")),
        ("static-sql-lineage", include_str!("../../tests/fixtures/advice/static-sql-lineage.toml")),
    ]
    .map(|(history, entries)| (history, replayed(entries)));
    let names = include_str!("../../tests/fixtures/advice/names.tsv");
    let kinds = [Kind::File, Kind::Module, Kind::Struct, Kind::Enum, Kind::Union, Kind::Trait, Kind::Type];
    let kinds = kinds.into_iter().chain([Kind::Class, Kind::Function]).map(|kind| (kind.word(), kind));
    let kinds: std::collections::BTreeMap<&str, Kind> = kinds.collect();
    let mut remarked = (0, 0);
    let mut shown = (0, 0);
    let count = |(right, wrong): &mut (usize, usize), judged: &str| match judged.split_once(' ').unwrap().0 {
        "right" => *right += 1,
        "wrong" => *wrong += 1,
        verdict => panic!("{verdict} is no judgement"),
    };
    let without = |judged: &str| judged.split_once(' ').unwrap().1.to_owned();
    for line in names.lines().filter(|line| !line.starts_with('#')) {
        let mut cells = line.split('\t').chain(std::iter::repeat(""));
        let [history, _, file, kind, name, fields, judged, near] = std::array::from_fn(|_| cells.next().unwrap());
        let items = &histories.iter().find(|(name, _)| *name == history).unwrap().1;
        // As the walls read it, the file beside a concept's folder is that concept's.
        let within = |folder: &str| file.starts_with(&format!("{folder}/")) || file == format!("{folder}.rs");
        let place = match items.iter().find(|item| within(&item.folder)) {
            Some(item) => Place::Item(&item.name),
            None if within("src/syncs") => Place::Synchronizations,
            None if within("src/shared") => Place::Shared,
            None => Place::Elsewhere,
        };
        let fields = fields.split_whitespace().map(str::to_owned).collect();
        let name = Name { kind: kinds[kind], name: name.into(), line: 1, fields };
        let remarks = remarks(items, edited(file, place), std::slice::from_ref(&name));
        let told: Vec<String> = remarks
            .iter()
            .map(|remark| format!("{} {} {}", remark.item, if remark.avoided { "avoids" } else { "owns" }, remark.word))
            .collect();
        let judged: Vec<&str> = judged.split("; ").filter(|judged| !judged.is_empty()).collect();
        assert_eq!(told, judged.iter().map(|judged| without(judged)).collect::<Vec<_>>(), "judge it: {line}");
        judged.iter().for_each(|judged| count(&mut remarked, judged));
        let nearest: Vec<&str> = nearest(items, place, &name).iter().map(|item| item.name.as_str()).collect();
        assert_eq!(nearest.join(" "), if near.is_empty() { String::new() } else { without(near) }, "judge it: {line}");
        if !near.is_empty() {
            count(&mut shown, near);
        }
    }
    // Right, then wrong. The bound of one wrong in ten is not met: these counts
    // stand here so that a change of what is told shows whether it comes nearer to it.
    assert_eq!((remarked, shown), ((1, 3), (3, 15)));
}
