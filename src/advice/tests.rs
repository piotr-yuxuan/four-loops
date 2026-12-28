// SPDX-License-Identifier: EUPL-1.2
//! What is expected here comes from `docs/reference/advice.md`, whose examples are held word for word.

use std::path::Path;

use super::*;
use crate::shared::source::Language;

const PAGE: &str = include_str!("../../docs/reference/advice.md");

fn words_of(list: &[&str]) -> Vec<(String, Option<String>)> {
    list.iter().map(|word| ((*word).to_owned(), None)).collect()
}

/// *Order*, as the page of the entry gives it, and beside it *Basket*, *Claim* and *Wall*.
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
            "Order",
            "Settle once what somebody buys and what they paid for it, so that nobody pays twice.",
            &["order", "payment"],
            vec![
                avoid("transaction", Some("payment"), None),
                avoid("purchase", Some("order"), None),
                avoid("status", Some("payment"), Some("once the order is paid")),
            ],
            "- For each order: its items, when it was placed and, once it is paid, its payment.\n\
             - place (items): a new order for these items waits to be paid.\n\
             - pay (order, payment): the order is paid, with this payment.",
        ),
        item(
            "Basket",
            "Hold what somebody is about to buy.\nEach once.",
            &["coupon"],
            vec![],
            "- For each shopper, its coupons.\n- add (coupon).",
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
    Edited { file, syncs: "src/syncs", place }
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
            "OrderStatus",
            "*Order* avoids *status* and says *payment*, once the order is paid: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/).",
        ),
        (
            "AllRules",
            "*Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: find where a definition is at \
                      odds with itself (src/claim/).",
        ),
        ("Layer", "*Wall* avoids *layer*; *Wall*: give each concept one place (src/wall/)."),
    ] {
        // Wherever the file lies, the item's own folder included.
        let folders = [Place::Item("Order"), Place::Item("Claim"), Place::Synchronizations, Place::Shared];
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
    // Alone in its type, the name shares one word with Order, too few to show it as near.
    for (file, place) in [("src/basket/checkout.rs", Place::Item("Basket")), ("src/main.rs", Place::Elsewhere)] {
        let given = told(file, place, "struct CheckoutPayment;\n");
        assert_eq!(given.len(), 1, "{given:?}");
        assert!(on_the_page(&given[0].replace(file, "src/basket/checkout.py")), "{given:?}");
    }
    let given = told("src/main.rs", Place::Elsewhere, "mod walls {}\n");
    let own = "`walls` (src/main.rs) holds the name of the concept *Wall*: give each concept one place (src/wall/). If";
    assert!(given[0].starts_with(own), "{given:?}");
    // Its name may be among its words to use, in whatever case.
    let given = told("src/main.rs", Place::Elsewhere, "struct Orders;\n");
    assert!(given[0].starts_with("`Orders` (src/main.rs) holds the name of the concept *Order*: settle"), "{given:?}");
}

#[test]
fn a_python_name_is_told_its_meaning_too() {
    let place = Place::Item("Basket");
    let text = "@dataclass\nclass TransactionManager:\n    ended: str\n    status: str\n    errors: list\n";
    let given = told("src/basket/checkout.py", place, text);
    assert_eq!(given.len(), 2, "{given:?}");
    assert!(given.iter().all(|line| on_the_page(line)), "{given:?}");
    let rust =
        told("src/basket/checkout.rs", place, "struct TransactionManager { ended: u8, status: u8, errors: u8 }\n");
    assert_eq!(rust.join("\n").replace(".rs)", ".py)"), given.join("\n"));
}

#[test]
fn a_new_files_name_is_told() {
    let name = Name::of(Path::new("src/basket/purchase.py")).unwrap();
    let given = remarks(&items(), edited("src/basket/purchase.py", Place::Item("Basket")), &[name]);
    assert_eq!(given.len(), 1);
    assert!(
        given[0]
            .to_string()
            .starts_with("`purchase` (src/basket/purchase.py): *Order* avoids *purchase* and says *order*: settle")
    );
    assert_eq!((given[0].item.as_str(), given[0].word.as_str(), given[0].avoided), ("Order", "purchase", true));
}

#[test]
fn the_meaning_is_the_words_own_where_its_bullet_gives_one() {
    let mut items = items();
    items[0].words[1].1 = Some("what was paid for an order, which is final".into());
    let said = |phrase: &str| asked(&items, phrase)[0].to_string();
    assert_eq!(said("payments"), "*Order* (src/order/) owns *payment*: what was paid for an order, which is final");
    // What is said instead of a word to avoid has the meaning.
    assert_eq!(
        said("transaction"),
        "*Order* (src/order/) avoids *transaction*, says *payment*: what was paid for an order, which is final"
    );
    assert!(said("purchase").ends_with(
        " says *order*: settle once what somebody buys and what they paid for it, so that nobody pays twice"
    ));
}

#[test]
fn an_owned_word_in_its_own_folder_is_silent() {
    let text = "struct Payment;\nmod order {}\n";
    assert!(told("src/order/mod.rs", Place::Item("Order"), text).is_empty());
    assert_eq!(told("src/basket/mod.rs", Place::Item("Basket"), text).len(), 2);
}

#[test]
fn an_owned_word_in_a_synchronization_is_silent() {
    assert!(told("src/syncs/order_paid.rs", Place::Synchronizations, "struct Payment;\n").is_empty());
}

#[test]
fn an_owned_word_among_the_shared_values_is_silent() {
    assert!(told("src/shared/ids.rs", Place::Shared, "struct OrderId;\n").is_empty());
}

#[test]
fn code_beside_its_folder_is_silent() {
    // `src/order.rs` lies in Order's place: the synchronization says so, as the walls read it.
    assert!(told("src/order.rs", Place::Item("Order"), "struct Payment;\n").is_empty());
}

#[test]
fn a_word_that_no_entry_knows_is_silent() {
    let advice =
        advise(&items(), edited("src/a.rs", Place::Elsewhere), &Language::Rust.names("struct Transactional;\n"));
    assert!(advice.is_silent(), "{advice}");
    assert_eq!(advice.to_string(), "");
}

#[test]
fn a_word_to_avoid_that_an_entry_uses_itself_is_told() {
    let mut items = items();
    items[1].text.push_str("\n- The layers of each coupon.");
    items[1].purpose = "Bring each layer in.".into();
    let given = remarks(&items, edited("src/a.rs", Place::Elsewhere), &Language::Rust.names("struct Layer;\n"));
    assert_eq!(given.iter().map(|remark| remark.word.as_str()).collect::<Vec<_>>(), ["layer"]);
}

#[test]
fn the_name_of_a_function_is_silent() {
    let text = "fn order_transaction() {}\nfn payment() {}\n";
    assert!(told("src/a.rs", Place::Elsewhere, text).is_empty());
    assert!(told("src/a.py", Place::Elsewhere, "def order_transaction(): pass\n").is_empty());
    // It does not hide a type of the same words.
    let added = Language::Rust.names("fn layer() {}\nstruct Layer;\n");
    let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added);
    assert_eq!(given.iter().map(|remark| remark.name.as_str()).collect::<Vec<_>>(), ["Layer"]);
}

#[test]
fn a_name_that_an_edit_moves_is_silent() {
    let added =
        Language::Rust.added("struct PurchaseTransaction;\nfn a() {}\n", "fn a() {}\nstruct PurchaseTransaction;\n");
    assert!(advise(&items(), edited("src/a.rs", Place::Elsewhere), &added).is_silent());
}

#[test]
fn tests_locals_and_a_traits_members_are_silent() {
    let text = "impl Item for A { fn transaction(&self) { let purchase = 1; struct Status; } }\n\
                #[cfg(test)]\nmod tests { struct Transaction; }\n#[cfg(test)]\nstruct Purchase;\n";
    assert!(told("src/a.rs", Place::Elsewhere, text).is_empty());
}

#[test]
fn three_remarks_at_most_the_avoided_words_first() {
    let text = "struct Payment;\nstruct Layer;\nstruct OrderTransaction;\nstruct Rule;\nstruct Purchase;\n";
    let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &Language::Rust.names(text));
    let named: Vec<&str> = given.iter().map(|remark| remark.name.as_str()).collect();
    assert_eq!(named, ["Layer", "OrderTransaction", "Rule"]);
    let text = "struct Payment;\nstruct Layer;\n";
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
    for (module, name) in [("layers", "Layer"), ("layer", "Layers"), ("order_statuses", "OrderStatus")] {
        let added = Language::Rust.names(&format!("mod {module} {{}}\nstruct {name};\n"));
        let given = remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added);
        assert_eq!(given.iter().map(|remark| remark.name.as_str()).collect::<Vec<_>>(), [module]);
    }
    let added = Language::Rust.names("struct Layer;\nstruct WallLayer;\nstruct LayerWall;\n");
    assert_eq!(remarks(&items(), edited("src/a.rs", Place::Elsewhere), &added).len(), 3, "other words, other names");
}

#[test]
fn a_new_type_is_shown_its_nearest_entries() {
    let given = told("src/a.rs", Place::Elsewhere, "enum Checkout { Placed, Paid, Shopper, Coupon, Add }\n");
    let near = "`Checkout` is a new type; the concepts nearest to it: *Basket* (src/basket/): hold what somebody is about to buy; *Order* \
                (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.";
    assert_eq!(given, [near]);
    // The concept in whose folder the type lies is not shown, and a function is no type.
    let inside = told("src/basket/a.rs", Place::Item("Basket"), "enum Checkout { Placed, Paid, Shopper, Coupon }\n");
    assert!(inside[0].contains("nearest to it: *Order*") && !inside[0].contains("*Basket*"), "{inside:?}");
    assert!(told("src/a.rs", Place::Elsewhere, "fn placed_paid() {}\n").is_empty());
}

#[test]
fn one_shared_word_shows_no_entry() {
    let shown = |text: &str| nearest(&items(), Place::Elsewhere, &Language::Rust.names(text)[0]).len();
    assert_eq!(shown("struct Item { done: u8 }\n"), 0);
    assert_eq!(shown("struct Item { item: u8, items: u8 }\n"), 0, "the same word again");
    assert_eq!(shown("struct Item { paid: u8 }\n"), 1);
}

#[test]
fn a_purpose_is_given_once_in_an_answer() {
    let voucher = "struct Voucher { items: u8, paid: u8 }\n";
    let given = told("src/a.rs", Place::Elsewhere, voucher);
    assert!(given.len() == 1 && on_the_page(&given[0]), "{given:?}");
    let given = told("src/a.rs", Place::Elsewhere, &format!("{voucher}struct Receipt {{ items: u8, placed: u8 }}\n"));
    let purposes = |lines: &[String]| lines.iter().filter(|line| line.contains("settle once")).count();
    assert_eq!((given.len(), purposes(&given)), (2, 1), "{given:?}");
    // A remark that gives the word's own meaning has not given the purpose.
    let mut items = items();
    items[0].words[1].1 = Some("what was paid for an order, which is final".into());
    let added = Language::Rust.names("struct VoucherTransaction { items: u8, paid: u8 }\n");
    let given = advise(&items, edited("src/a.rs", Place::Elsewhere), &added).to_string();
    assert!(given.contains("nearest to it: *Order* (src/order/): settle once"), "{given}");
}

#[test]
fn a_word_that_three_entries_hold_brings_none_nearer() {
    let mut items = items();
    let added = &Language::Rust.names("struct Item { paid: u8 }\n")[0];
    items[1].text.push_str(" item");
    assert_eq!(nearest(&items, Place::Elsewhere, added).len(), 1);
    items[2].text.push_str(" items");
    assert!(nearest(&items, Place::Elsewhere, added).is_empty());
}

#[test]
fn three_entries_and_three_types_are_shown_at_most() {
    let item = |(name, text): (&str, &str)| Item { name: name.into(), text: text.into(), ..items()[3].clone() };
    let items = [("Order", "red fox"), ("Loan", "old oak"), ("Shelf", "wet mud"), ("Book", "big sky, old")].map(item);
    let types: Vec<String> = (1..=4).map(|at| format!("enum T{at} {{ BigSky, OldOak, RedFox, WetMud }}\n")).collect();
    let added = Language::Rust.names(&types.concat());
    let near = nearest(&items, Place::Elsewhere, &added[0]);
    // The nearest first, then in the order of the entries.
    assert_eq!(near.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["Book", "Order", "Loan"]);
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
    let given = answered("payment", &[]);
    assert_eq!(given.len(), 1);
    assert!(PAGE.contains(&format!("\n{}\n```\n", given[0])), "{given:?}");
    assert!(answered("Walls", &[])[0].starts_with("*Wall* (src/wall/) owns *Wall*: give each concept one place"));
}

#[test]
fn asking_a_word_to_avoid_gives_what_to_say() {
    let given = answered("transaction", &[]);
    assert_eq!(given.len(), 1);
    assert!(PAGE.contains(&format!("```text\n{}\n", given[0])), "{given:?}");
    let status = &answered("order status", &[])[0];
    assert!(status.starts_with("*Order* (src/order/) avoids *status*, says *payment*, once the order is paid: settle"));
    let rule = "*Claim* (src/claim/) avoids *rule*: a claim is to be broken, not obeyed; *Claim*: find where";
    assert!(answered("rule", &[])[0].starts_with(rule));
}

#[test]
fn asking_gives_the_names_that_hold_the_word() {
    let order = format!("{}struct Payment;\n", "\n".repeat(11));
    let mut files = vec![
        ("src/order/mod.rs", Some("Order"), order.as_str()),
        ("src/report.py", None, "\n\ndef payment_of(): pass\ndef other(): pass\n"),
    ];
    let given = answered("payment", &files);
    let expected = "names that hold it (methods and constants are not read):\nsrc/order/mod.rs:12: Payment (struct, in Order)\nsrc/report.py:3: payment_of (function)";
    assert_eq!(given[1..].join("\n"), expected);
    assert!(PAGE.contains(&format!("```text\n{expected}\nand 14 more\n```")));
    // A name is no meaning: the names alone are given of a word that no concept holds.
    assert_eq!(
        answered("other", &files)[..],
        ["names that hold it (methods and constants are not read):", "src/report.py:4: other (function)"]
    );
    // Twenty are shown at most: these, two of them above, are all that there are.
    let twenty: String = (0..18).map(|at| format!("fn payment_{at}() {{}}\n")).collect();
    files.push(("src/many.rs", None, &twenty));
    let given = answered("payment", &files);
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20, "src/many.rs:18: payment_17 (function)"));
    files.pop();
    let many: String = (0..32).map(|at| format!("fn payment_{at}() {{}}\n")).collect();
    files.push(("src/many.rs", None, &many));
    let given = answered("payment", &files);
    assert_eq!(answered("payments", &files), given, "the word may be asked in the plural");
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20 + 1, "and 14 more"));
    // Twenty are all shown, and none are more.
    let twenty: String = (0..20).map(|at| format!("fn payment_{at}() {{}}\n")).collect();
    let given = answered("payment", &[("src/twenty.rs", None, &twenty)]);
    assert_eq!((given.len(), given.last().unwrap().as_str()), (1 + 1 + 20, "src/twenty.rs:20: payment_19 (function)"));
}

#[test]
fn asking_an_unknown_word_gives_the_nearest_entries() {
    let given = answered("missing items", &[]);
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
