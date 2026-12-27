// SPDX-License-Identifier: EUPL-1.2
//! The claims of four-loops' own concepts, `src/<concept>/CONCEPT.als`. `make concepts` checks that they hold.
//! Here, each is shown to say something: a fault is planted in an action, and the claims that speak of it break. A
//! claim that no fault breaks would hold whatever the entry means. Which claims break follows from the sentences
//! that they quote; the form of a finding is that of `docs/reference/claims.md`.

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use common::Project;

/// A fault: the concept; its action, or what verifying says; a text of it; what takes that text's place; and every
/// claim that then breaks.
type Fault = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str]);

const FAULTS: [Fault; 49] = [
    // Anybody accepts.
    (
        "acceptance",
        "accept",
        "who = Owner",
        "",
        &["OnlyTheOwnerAccepts", "AProposalWaits", "EachProposalWaits", "UntilAcceptedOrUndone"],
    ),
    // What is recorded is what the item said, not the proposal that the owner was shown.
    (
        "acceptance",
        "accept",
        "pre.accepted - i -> Text + i -> shown",
        "pre.accepted - i -> Text + i -> pre.says[i]",
        &["AnyChangeShows", "AcceptingEndsIt", "TheOwnerDecides", "UntilAcceptedOrUndone"],
    ),
    // The owner's yes keeps the item as it is, and the proposal is lost.
    (
        "acceptance",
        "accept",
        "(some pre.proposed[i] implies pre.proposed[i] else pre.says[i])",
        "pre.says[i]",
        &["TheOwnerDecides"],
    ),
    // The proposal stays beside the item that it became.
    ("acceptance", "accept", "pre.proposed - i -> Text", "pre.proposed", &["AcceptingEndsIt"]),
    // A proposal counts at once.
    ("acceptance", "propose", "pre.accepted", "pre.accepted ++ i -> t", &["OnlyTheOwnerAccepts", "TheOwnerDecides"]),
    // A proposal changes the item itself.
    ("acceptance", "propose", "pre.says", "pre.says ++ i -> t", &["TheOwnerDecides"]),
    // A proposal undoes an edit made in place.
    ("acceptance", "propose", "pre.says", "pre.says ++ i -> pre.accepted[i]", &["TheOwnerDecides"]),
    // A proposal takes the place of the one that waits, unseen.
    ("acceptance", "propose", "pre.proposed[i].asks in t.asks", "", &["EachProposalWaits"]),
    // Anybody declines.
    ("acceptance", "decline", "who = Owner", "", &["AProposalWaits", "EachProposalWaits"]),
    // The owner's no is recorded as a yes.
    ("acceptance", "decline", "pre.accepted", "pre.accepted ++ i -> pre.says[i]", &["TheOwnerDecides"]),
    // An item that is gone does not show.
    (
        "acceptance",
        "awaiting",
        "s.says[i] != s.accepted[i]",
        "some s.says[i] and s.says[i] != s.accepted[i]",
        &["AnyChangeShows", "UntilAcceptedOrUndone"],
    ),
    // A proposal shows, and a change in place does not.
    ("acceptance", "awaiting", "s.says[i] != s.accepted[i] or ", "", &["AnyChangeShows", "Story"]),
    // A change in place shows, and a proposal does not.
    ("acceptance", "awaiting", " or some s.proposed[i]", "", &["AProposalWaits"]),
    // One more name brings back the remarks that were answered.
    ("advice", "add", "post.explained = pre.explained", "no post.explained", &["EachNameAnswersForItself"]),
    // The name that takes another's place is not looked at.
    ("advice", "mend", "Item + m -> ", "Item - m -> ", &["ItIsTold"]),
    // Mending one name ends the remarks on all.
    ("advice", "mend", "pre.remarks - n -> Item + m", "m", &["ItIsTold", "EachNameAnswersForItself", "Story"]),
    // The reason is not kept.
    ("advice", "explain", "pre.explained + n", "pre.explained", &["EachNameAnswersForItself"]),
    // One reason answers for every name.
    ("advice", "explain", "pre.explained + n", "pre.explained + pre.added", &["EachNameAnswersForItself"]),
    // A claim that held once is not tried again.
    ("claim", "check_claims", "pre.stated & of.i", "pre.stated & of.i - pre.held", &["OddsAreFound"]),
    // Nobody asks whether the item allows any world.
    ("claim", "check_claims", " + { odd: i | no odd.allows }", "", &["OddsAreFound"]),
    // The counterexample is a world that the item does not allow.
    ("claim", "check_claims", "in i.allows & c.falseIn\n", "in c.falseIn\n", &["CounterexampleIsReal"]),
    // A claim that holds has done its work, and goes.
    ("claim", "check_claims", "post.stated = pre.stated", "post.stated = pre.stated - post.held", &["ClaimsAreKept"]),
    // A claim holds until somebody tries it.
    ("claim", "state_claim", "pre.held", "pre.held + c", &["ClaimsAreKept"]),
    // A claim that breaks is taken out.
    ("claim", "check_claims", "post.stated = pre.stated", "post.stated = pre.stated & post.held", &["ClaimsAreKept"]),
    // One more claim takes the place of the others.
    ("claim", "state_claim", "pre.stated + c", "c", &["ClaimsAreKept", "Story"]),
    // Anybody revises.
    ("concept", "define", "who = Owner", "", &["InTheOwnersWords", "EveryReaderFindsIt"]),
    // An entry stays once it is retired.
    ("concept", "retire", "pre.entry - c -> Entry", "pre.entry", &["EveryReaderFindsIt"]),
    // A reader is given again what they found the first time.
    (
        "concept",
        "read",
        "pre.found - who -> c -> Entry + who -> c -> pre.entry[c]",
        "who -> c -> pre.entry[c] ++ pre.found",
        &["EveryReaderFindsIt", "Story"],
    ),
    // The line of an item that is gone passes.
    (
        "page",
        "out_of_step",
        "s.page[i] != s.line[i]",
        "some s.line[i] and s.page[i] != s.line[i]",
        &["WhatPassesIsInStep"],
    ),
    // Writing leaves that line on the page.
    ("page", "write", "post.page = pre.line", "post.page = pre.page ++ pre.line", &["WrittenAgainItPasses"]),
    // Writing puts the new line beside the former.
    ("page", "write", "post.page = pre.line", "post.page = pre.page + pre.line", &["WrittenAgainItPasses"]),
    // An agent starts without the page.
    ("page", "start", " + a -> pre.page", "", &["WhatPassesIsInStep", "Story"]),
    // The recommendation comes with the question.
    ("question", "ask", "post.seen = pre.seen", "post.seen = pre.seen + q", &["ShownOnlyAfter", "Story"]),
    // Anybody answers.
    ("question", "answer", "who = Owner and ", "", &["AnswerIsKept"]),
    // Another answer is recorded than the one given.
    ("question", "answer", "q -> a", "q -> First", &["AnswerIsKept"]),
    // One question answered puts the others away.
    ("question", "answer", "post.asked = pre.asked", "post.asked = q", &["ItWaitsForThem"]),
    // The recommendation follows a not yet.
    ("question", "not_yet", "post.seen = pre.seen", "post.seen = pre.seen + q", &["ShownOnlyAfter", "Story"]),
    // Not yet puts the question away.
    ("question", "not_yet", "post.asked = pre.asked", "post.asked = pre.asked - q", &["ItWaitsForThem", "Story"]),
    // Anybody withdraws a question that the owner answered, and the answer goes with it.
    ("question", "withdraw", "q in pre.answers.Answer implies who = Owner", "", &["AnswerIsKept", "WithdrawnByWhom"]),
    // Only the owner withdraws, whether they answered or not.
    ("question", "withdraw", "q in pre.answers.Answer implies who = Owner", "who = Owner", &["WithdrawnByWhom"]),
    // The recommendation of a question that is gone counts as seen, without an answer.
    ("question", "withdraw", "pre.seen - q", "pre.seen", &["ShownOnlyAfter"]),
    // Whoever withdraws one question takes the others along.
    ("question", "withdraw", "pre.asked - q", "none", &["ItWaitsForThem", "WithdrawnByWhom"]),
    // One more question puts away those that are answered.
    ("question", "ask", "pre.asked + q", "pre.asked - pre.answers.Answer + q", &["WithdrawnByWhom"]),
    // A folder that is declared is no concept's.
    ("wall", "declare", "pre.concepts + f", "pre.concepts", &["Story"]),
    // A concept may import another.
    ("wall", "named", "s.concepts + Syncs - s.lies[a]", "Syncs", &["EachCrossingIsNamed", "NoWayRound", "Story"]),
    // A concept may not import itself.
    ("wall", "named", " - s.lies[a]", "", &["EachCrossingIsNamed"]),
    // The synchronizations may not import a concept.
    ("wall", "named", "s.concepts + Shared", "s.concepts + Shared + Syncs", &["ItBelongsThere"]),
    // The shared folder may import a concept.
    ("wall", "named", "s.concepts + Shared", "s.concepts", &["NoWayRound"]),
    // A concept may import the synchronizations.
    ("wall", "named", "s.concepts + Syncs", "s.concepts", &["NoWayRound"]),
];

#[test]
fn each_claim_of_ours_breaks_when_its_action_is_spoiled() {
    common::alloy();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |concept: &str, file: &str| std::fs::read_to_string(source.join(concept).join(file));
    let project = Project::new();
    project.configure("");
    for (number, (concept, action, from, to, _)) in FAULTS.iter().enumerate() {
        let claims = read(concept, "CONCEPT.als").unwrap();
        // An action begins at its name, and ends before the comment on what follows it.
        let (head, rest) = claims.split_at(claims.find(&format!(" {action}[")).expect(action));
        let (body, tail) = rest.split_at(rest.find("\n--").unwrap());
        assert!(body.contains(from), "{concept}: {from:?} stands in {body}");
        let entry = read(concept, "CONCEPT.md").unwrap().replacen("# ", &format!("# {number} "), 1);
        let spoiled = format!("{head}{}{tail}", body.replacen(from, to, 1));
        project.concept(&format!("{concept}-{number}"), &entry, Some(&spoiled));
    }
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 1, "claims that break fail the check:\n{output}\n{}", run.stderr());
    for (number, (concept, action, from, to, breaks)) in FAULTS.iter().enumerate() {
        let of_file = format!("error: claim: src/{concept}-{number}/CONCEPT.als:");
        // The claim's name comes after its line.
        let named = output.lines().filter_map(|line| line.strip_prefix(&of_file)).map(|finding| {
            let finding = finding.trim_start_matches(|c: char| c.is_ascii_digit() || c == ':' || c == ' ');
            finding.split([' ', ':']).next().unwrap_or_default()
        });
        let named: BTreeSet<&str> = named.collect();
        let foretold = breaks.iter().copied().collect();
        assert_eq!(named, foretold, "{concept}: what breaks when {action} has {to:?} in place of {from:?}");
    }
    for folder in std::fs::read_dir(&source).unwrap() {
        let concept = folder.unwrap().file_name().into_string().unwrap();
        let claims = read(&concept, "CONCEPT.als").unwrap_or_default();
        for command in claims.lines().filter_map(|line| line.strip_prefix("check ").or(line.strip_prefix("run "))) {
            let name = command.split(' ').next().unwrap();
            let breaks = |fault: &Fault| fault.0 == concept && fault.4.contains(&name);
            assert!(FAULTS.iter().any(breaks), "no fault breaks {concept}.{name}, which so says nothing");
        }
    }
}
