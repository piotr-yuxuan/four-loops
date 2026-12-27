// SPDX-License-Identifier: EUPL-1.2
//! A question asked, answered by the owner or withdrawn, and what follows from the answer. No entry changes
//! by it: the sentence that the owner chose is written in a proposal, which they then accept.

use std::io::Read;
use std::path::Path;

use super::agent_edits_entry::Answer as ToAgent;
use super::command_line::Stop;
use super::project::{self, Found, Project};
use super::{claim_broken, recorded, terminal};
use crate::acceptance::{self, Standing};
use crate::journal::{Event, What};
use crate::question::{self, Answer, Choice, Dialog, Question, Said};
use crate::shared::day::today;
use crate::shared::file;
use crate::{claim, concept};

/// What is still to follow from a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    Nothing,
    /// The owner is to answer, or to confirm an answer that nothing else shows them. The text goes on
    /// after the question's id.
    Owner(String),
    /// This sentence is to stand in an entry.
    Sentence(String),
}

/// What is left of a question, as the project stands. An answer relayed by an agent whose sentence was
/// accepted before it proposes nothing: the owner would never see it.
pub fn left(project: &Project, question: &Question) -> Left {
    let Some(answer) = &question.answer else {
        return Left::Owner(format!(", about {}, is open", question.about));
    };
    let sentence = question.sentence();
    if answer.followed.is_some() {
        return Left::Nothing;
    }
    if sentence.is_none_or(|sentence| project.concepts.iter().any(|found| stood(found, sentence))) {
        let unseen = || Left::Owner(" was answered through an agent".into());
        return if answer.relayed { unseen() } else { Left::Nothing };
    }
    let waiting = |sentence: &&str| !project.concepts.iter().any(|found| holds(&found.entry, sentence));
    sentence.filter(waiting).map_or(Left::Nothing, |sentence| Left::Sentence(sentence.to_owned()))
}

/// The open questions about a concept, by id, each of which names it in any of the ways that a command does.
pub fn open_about<'p>(project: &'p Project, found: &'p Found) -> impl Iterator<Item = (&'p str, &'p Question)> {
    let open = |question: &&Question| question.answer.is_none() && project.is_named(found, &question.about);
    project.questions.iter().filter_map(move |(id, question)| Some((id.as_str(), question.as_ref().ok().filter(open)?)))
}

/// Marks as followed each answer whose sentence stands in the text of a concept that the owner accepted just now,
/// `found` being that concept as it was shown to them. An answer that an agent relayed is followed only
/// if they were shown its sentence. The project is as it stands after they answered, so that no question
/// answered or withdrawn meanwhile is written over. Gives the files written, from the root.
pub fn follow(project: &Project, found: &Found) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for (id, question) in &project.questions {
        let Ok(question) = question else { continue };
        let (Some(answer), Some(sentence)) = (&question.answer, question.sentence()) else { continue };
        let shown = !answer.relayed || !stood(found, sentence);
        if answer.followed.is_none() && shown && holds(&found.entry, sentence) {
            let answer = Some(Answer { followed: Some(today()), ..answer.clone() });
            project.write(&question::path(id), &Question { answer, ..question.clone() }.text())?;
            written.push(question::path(id));
        }
    }
    Ok(written)
}

fn holds<E>(entry: &Result<concept::Entry, E>, sentence: &str) -> bool {
    entry.as_ref().is_ok_and(|entry| entry.holds(sentence))
}

/// Whether a sentence stands in the entry of a concept as the owner last accepted it.
fn stood(found: &Found, sentence: &str) -> bool {
    found.standing() == Standing::Accepted && found.written.as_ref().is_some_and(|entry| holds(entry, sentence))
}

/// Asks the owner a question, read on standard input. One that a claim raises, named as `run.EndsOnce`, needs no
/// more than that name.
pub fn ask(project: &Project, id: &str, claim: Option<&str>) -> Result<u8, Stop> {
    if !question::is_id(id) {
        return Err(Stop::Unable(format!(
            "{id:?} names no question: write a letter or a digit, then letters, digits, `.`, `_` and `-`, all of ASCII"
        )));
    }
    let known = claim.map(|claim| claim_broken::known(project, claim)).transpose()?;
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|error| format!("standard input: {error}"))?;
    let question = Question::ask(&text, known, today());
    let question = question.map_err(|reason| Stop::Refused(format!("not asked: {reason}")))?;
    let file = question::path(id);
    // Alloy and whoever writes the question may take minutes, in which another asker takes the name.
    if project.root.join(&file).exists() {
        return Err(Stop::Refused(format!(
            "{file} is there already: give this question another name. If the one there is your own, asked wrong and \
             answered by nobody, run `four-loops question withdraw {id}`, then ask it anew"
        )));
    }
    project.write(&file, &question.text())?;
    record(project, id, &question, Some(question.from.clone()), recorded::event(What::QuestionAsked));
    terminal::show(&format!("asked, in {file}\n{}\n", answered_with(project, id)));
    Ok(0)
}

/// How the owner answers a question.
fn answered_with(project: &Project, id: &str) -> String {
    format!("The owner answers with `{}`", terminal::command(&project.root, &format!("question answer {id}")))
}

/// Shows a question, or each one that awaits the owner, and how they answer it while it does: the recommendation
/// comes with the answer and never before.
pub fn show(project: &Project, id: Option<&str>) -> Result<u8, Stop> {
    let questions: Vec<(&str, &Question)> = match id {
        Some(id) => vec![(id, known(project, id)?)],
        None => {
            let read =
                project.questions.iter().filter_map(|(id, question)| Some((id.as_str(), question.as_ref().ok()?)));
            read.filter(|(_, question)| matches!(left(project, question), Left::Owner(_))).collect()
        }
    };
    if questions.is_empty() {
        terminal::show("No question awaits the owner.\n");
    }
    for (id, question) in questions {
        terminal::show(&format!("{id}\n{}", question.before()));
        if let Some(answer) = &question.answer {
            terminal::show(&format!("\nAnswered: {answer}\n{}", question.after().unwrap_or_default()));
        }
        if let Left::Owner(_) = left(project, question) {
            terminal::show(&format!("\n{}\n", answered_with(project, id)));
        }
        terminal::show("\n");
    }
    Ok(0)
}

/// Puts a question to the owner at their terminal, and keeps their answer before it shows the
/// recommendation, after which they may change it. They may answer again, which confirms or replaces an answer
/// that an agent relayed.
pub fn answer(project: &Project, id: &str) -> Result<u8, Stop> {
    let question = known(project, id)?;
    terminal::attended(
        "only the owner answers, at a terminal: what they answered in conversation is recorded with `--choice` and \
         `--words`",
    )?;
    terminal::show(&question.before());
    let (until_now, answers) = match &question.answer {
        Some(answer) => (
            format!("\nThe answer kept until now: {answer}\n"),
            ": the same one confirms that answer, another replaces it. `not yet` opens the question again, and \
             anything else changes nothing.",
        ),
        None => (String::new(), ", or `not yet`. Anything else changes nothing."),
    };
    terminal::show(&format!("{until_now}\nAnswer `1`, `2` or `neither`, with words after it if you like{answers}\n"));
    let typed = |question: &Question| -> Result<Option<Question>, Stop> {
        Ok(match Said::read(&terminal::ask()?.unwrap_or_default()) {
            Said::Nothing => None,
            Said::NotYet => Some(Question { answer: None, ..question.clone() }),
            Said::Chosen(choice, words) => Some(answered(project, question, choice, words, false)),
        })
    };
    let Some(mut kept) = typed(question)? else {
        terminal::show(
            "That is none of `1`, `2`, `neither` and `not yet`: nothing changed. To answer, run the same command \
             again.\n",
        );
        return Ok(0);
    };
    keep(project, id, question, &kept, None)?;
    if let Some(recommendation) = question.after().filter(|_| kept.answer.is_some()) {
        terminal::show(&format!("\nYour answer is kept. {recommendation}"));
        terminal::show("\nEnter keeps your answer; another one replaces it, and `not yet` opens the question again.\n");
        if let Some(again) = typed(&kept)?.filter(|again| *again != kept) {
            keep(project, id, &kept, &again, None)?;
            kept = again;
        }
    }
    terminal::show(&follows(id, &kept));
    Ok(0)
}

/// The answer to an agent that opens a dialog of choices on questions of these texts. One that could be the id of a
/// question is four-loops', and is put alone, in the words of its file.
pub fn put(folder: &Path, texts: &[&str]) -> ToAgent {
    let named = texts.iter().find(|text| question::is_id(text));
    let (Some(id), Some(root)) = (named, project::root(folder)) else { return ToAgent::Silent };
    let dialog = |project| Ok(known(&project, id)?.dialog(terminal::escaped));
    match Project::read(&root).map_err(Stop::from).and_then(dialog) {
        _ if texts.len() > 1 => ToAgent::Refused(format!("{id} is put alone: open one dialog for each question")),
        Ok(dialog) => ToAgent::Put(dialog),
        Err(Stop::Refused(why) | Stop::Unable(why)) => ToAgent::Refused(format!(
            "in {}: {why}. One word alone names a question of four-loops: write one of your own as a sentence",
            root.display()
        )),
    }
}

/// Keeps what the owner replied in a dialog as their own answer, when what it had `shown` is a question of the
/// project, word for word as it stands now.
pub fn replied(folder: &Path, shown: impl Fn(&Dialog) -> bool, reply: &str, session: Option<String>) -> ToAgent {
    let Some(Ok(project)) = project::root(folder).map(|root| Project::read(&root)) else { return ToAgent::Silent };
    let questions = project.questions.iter().filter_map(|(id, question)| Some((id, question.as_ref().ok()?)));
    let mut put = questions.map(|(id, question)| (id, question, question.dialog(terminal::escaped)));
    let Some((id, question, dialog)) = put.find(|(.., dialog)| shown(dialog)) else { return ToAgent::Silent };
    let kept = match Said::picked(&dialog, reply) {
        Said::NotYet => return ToAgent::Silent,
        Said::Nothing => {
            let record = format!("question answer {id} --choice <1, 2 or neither> --words '<their words>'");
            return ToAgent::Told(format!(
                "nothing is kept of {id}: this reply picks no ending. If the owner settled it in their own words, record \
                 these as they are, with `{}`, where 1 is \"{}\" and 2 is \"{}\": the second and the third row that they \
                 saw, after `Not now`. If they had answered it themself before, put it to them again instead, to pick an \
                 ending",
                terminal::command(&project.root, &record),
                dialog.options[1].0,
                dialog.options[2].0
            ));
        }
        Said::Chosen(choice, words) => answered(&project, question, choice, words, false),
    };
    if let Err(Stop::Refused(reason) | Stop::Unable(reason)) = keep(&project, id, question, &kept, session) {
        return ToAgent::Told(reason);
    }
    ToAgent::Kept(terminal::escaped(&kept.told().unwrap_or_default()), to_tell(id, &kept))
}

/// Records what the owner answered in conversation, and gives what to tell them of it. An answer that they gave
/// themself is not replaced so.
pub fn relay(project: &Project, id: &str, choice: &str, words: Option<String>) -> Result<u8, Stop> {
    let question = known(project, id)?;
    if question.answer.as_ref().is_some_and(|answer| !answer.relayed) {
        let command = terminal::command(&project.root, &format!("question answer {id}"));
        return Err(Stop::Refused(format!(
            "the owner answered {id} themself: they alone change it, in Claude's dialog or with `{command}`"
        )));
    }
    let kept = match Said::read(choice) {
        Said::Chosen(choice, None) => answered(project, question, choice, words, true),
        Said::NotYet => Question { answer: None, ..question.clone() },
        _ => return Err(Stop::Unable(format!("--choice {choice:?} is none of `1`, `2`, `neither` and `not yet`"))),
    };
    keep(project, id, question, &kept, None)?;
    terminal::show(&to_tell(id, &kept));
    Ok(0)
}

/// Removes a question that no longer matters. The owner alone removes one that holds an answer, or one that
/// does not read and may hold one.
pub fn withdraw(project: &Project, id: &str) -> Result<u8, Stop> {
    let Some(question) = project.questions.get(id) else { return Err(known(project, id).unwrap_err()) };
    if !question.as_ref().is_ok_and(|question| question.answer.is_none()) {
        terminal::attended("only the owner withdraws a question that holds an answer, at a terminal")?;
    }
    project.remove(&question::path(id))?;
    let about = question.as_ref().ok().map(|question| question.about.clone());
    let withdrawn = Event { name: Some(id.into()), concept: about, ..recorded::event(What::QuestionWithdrawn) };
    recorded::record(&project.root, withdrawn);
    terminal::show(&format!("withdrawn: {id}\n"));
    Ok(0)
}

/// The question of this id, or why it cannot be put to anybody.
fn known<'p>(project: &'p Project, id: &str) -> Result<&'p Question, Stop> {
    let unknown =
        || format!("no question is named {id:?}: `four-loops question show` lists those that wait for the owner");
    let question = project.questions.get(id).ok_or_else(|| Stop::Unable(unknown()))?;
    question.as_ref().map_err(|reason| Stop::Refused(format!("{} does not read: {reason}", question::path(id))))
}

/// A question with this answer, already followed when the entry that the owner accepted says it: an agent's word
/// is not enough for that. The same choice without words, from the owner, confirms the answer kept, words included.
fn answered(project: &Project, question: &Question, choice: Choice, words: Option<String>, relayed: bool) -> Question {
    let former = question.answer.as_ref().filter(|former| !relayed && former.choice == choice);
    let words = words.or_else(|| former?.words.clone());
    let answer = Answer { on: today(), choice, words, relayed, followed: None };
    let mut answered = Question { answer: Some(answer), ..question.clone() };
    let says = |sentence| project.concepts.iter().any(|found| stood(found, sentence));
    let followed = !relayed && answered.sentence().is_some_and(says);
    if let Some(answer) = answered.answer.as_mut().filter(|_| followed) {
        answer.followed = Some(today());
    }
    answered
}

/// Writes a question in the place of what was read of it, unless its file changed meanwhile, and records the
/// answer, or that a question which had one is asked again, in this session where one is known.
fn keep(project: &Project, id: &str, read: &Question, kept: &Question, session: Option<String>) -> Result<(), Stop> {
    let file = question::path(id);
    if file::read(&project.root.join(&file)).ok().and_then(|text| Question::read(&text).ok()).as_ref() != Some(read) {
        return Err(Stop::Refused(format!("{file} changed meanwhile: nothing is kept, begin again")));
    }
    project.write(&file, &kept.text())?;
    let event = |what| Event { session, ..recorded::event(what) };
    match (&kept.answer, &read.answer) {
        (Some(answer), before) => {
            let recommended = kept.follows_recommendation(answer);
            let what = What::QuestionAnswered {
                choice: answer.choice.to_string(),
                recommended,
                // Whoever answered before was then shown the recommendation.
                replaced: recommended.is_some() && before.as_ref().is_some_and(|before| before.choice != answer.choice),
                relayed: answer.relayed,
                claim: claim_broken::raised(kept).map(str::to_owned),
            };
            record(project, id, kept, answer.words.clone(), event(what));
        }
        (None, Some(_)) => record(project, id, kept, Some(kept.from.clone()), event(What::QuestionAsked)),
        (None, None) => {}
    }
    Ok(())
}

/// Records what happened to a question.
fn record(project: &Project, id: &str, question: &Question, said: Option<String>, event: Event) {
    let (name, concept) = (Some(id.to_owned()), Some(question.about.clone()));
    recorded::record(&project.root, Event { name, concept, said, ..event });
}

/// What an agent is to tell the owner of an answer kept, where there is one, and what follows from it.
fn to_tell(id: &str, question: &Question) -> String {
    let told = question.told().map_or_else(String::new, |told| {
        format!("Tell the owner this in your last message:\n\n{}\n\n", terminal::escaped(&told))
    });
    told + &follows(id, question)
}

/// What follows from an answer, in the words of whoever is to do it.
fn follows(id: &str, question: &Question) -> String {
    let Some(answer) = &question.answer else { return format!("{id} is open.\n") };
    match (question.sentence(), answer.choice) {
        (None, Choice::Neither) => {
            "What follows: neither ending is right, and the owner's words say why. If they can be taken in two \
             ways, ask again, as another case.\n"
                .into()
        }
        (None, _) if claim_broken::raised(question).is_some() => {
            "What follows: an agent mends the claims, or the sentence that they state, in a proposal, as the ending \
             chosen says. `four-loops check` fails while the claim breaks.\n"
                .into()
        }
        (None, _) => "What follows: no entry changes. The code is to do what the ending chosen says.\n".into(),
        (Some(_), _) if answer.followed.is_some() => {
            "What follows: nothing, since the entry that the owner accepted says so already.\n".into()
        }
        (Some(sentence), _) => format!(
            "What follows: an agent writes this sentence in the proposal of the entry, `{}`, and the claim that \
             states it in `{}`, for the owner to accept:\n\n  {sentence}\n\n\
             `four-loops check` keeps a note until an entry holds it.\n",
            acceptance::proposal_of(concept::FILE),
            acceptance::proposal_of(claim::FILE)
        ),
    }
}
