//! Questions: a decision brought to the owner as one small case with two endings, the recommendation
//! held back until they answer, and their answer kept. The file of a question is as
//! `docs/reference/questions.md` gives it. Nothing here touches the disk.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::shared::day::Day;
use crate::shared::line::after;

/// The folder of the questions, from the project's root.
pub const FOLDER: &str = ".four-loops/questions";

/// A question to the owner, then their answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Its subject, such as a concept.
    pub about: String,
    /// Where it came from, such as a claim that breaks.
    pub from: String,
    pub asked: Day,
    pub case: String,
    /// Two of them.
    #[serde(rename = "ending")]
    pub endings: Vec<Ending>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<Recommendation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
}

/// One way in which the case may end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ending {
    pub happens: String,
    /// The sentence that then holds, where the choice comes down to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
}

/// The ending that the asker would choose, 1 or 2, which the owner sees after their answer only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recommendation {
    pub ending: usize,
    pub because: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub on: Day,
    pub choice: Choice,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Recorded by an agent, from what the owner said in conversation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub relayed: bool,
    /// The day when nothing more was to follow from the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed: Option<Day>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    #[serde(rename = "1")]
    First,
    #[serde(rename = "2")]
    Second,
    #[serde(rename = "neither")]
    Neither,
}

/// What the owner says of a question that is put to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Chosen(Choice, Option<String>),
    /// The question stays open, or is open again.
    NotYet,
    /// None of the answers that a question takes.
    Nothing,
}

/// What an asker gives: a question without the day and the answer, which are not theirs to write.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    about: String,
    from: String,
    case: String,
    #[serde(rename = "ending", default)]
    endings: Vec<Ending>,
    recommendation: Option<Recommendation>,
}

/// What is known of a question before its asker writes anything, as when it comes from something that is at odds
/// with itself. The asker may tell the case and its endings better, and not say what it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub about: String,
    pub from: String,
    pub case: Option<String>,
    pub endings: Vec<Ending>,
}

impl Question {
    /// Asks a question on a day, from the text that an asker gives and what was known before, or says why it is
    /// none.
    pub fn ask(text: &str, known: Option<Known>, asked: Day) -> Result<Question, String> {
        let said = |error: toml::de::Error| error.to_string().trim_end().to_owned();
        let Asked { about, from, case, endings, recommendation } = match known {
            None => toml::from_str(text).map_err(said)?,
            Some(known) => {
                let mut given: toml::Table = toml::from_str(text).map_err(said)?;
                for (key, value) in [("about", known.about), ("from", known.from)] {
                    if given.insert(key.into(), value.into()).is_some() {
                        return Err(format!("`{key}` is known already: leave it out"));
                    }
                }
                if let Some(case) = known.case {
                    given.entry("case").or_insert(case.into());
                }
                let endings = toml::Value::try_from(known.endings).expect("endings serialize");
                given.entry("ending").or_insert(endings);
                given.try_into().map_err(said)?
            }
        };
        Question { about, from, asked, case, endings, recommendation, answer: None }.sound()
    }

    /// Reads the file of a question, or says in one line why it does not read.
    pub fn read(text: &str) -> Result<Question, String> {
        toml::from_str::<Question>(text).map_err(|error| error.message().replace('\n', " "))?.sound()
    }

    /// The question itself, when what no type says of it holds too.
    fn sound(self) -> Result<Question, String> {
        if self.endings.len() != 2 {
            return Err(format!(
                "a question has two endings, each under `[[ending]]`: this one has {}",
                self.endings.len()
            ));
        }
        let said = [("about", &self.about), ("from", &self.from), ("case", &self.case)];
        let happens = self.endings.iter().map(|ending| ("happens", &ending.happens));
        let says = self.endings.iter().filter_map(|ending| Some(("says", ending.says.as_ref()?)));
        let because = self.recommendation.iter().map(|recommendation| ("because", &recommendation.because));
        let mute = said.into_iter().chain(happens).chain(says).chain(because).find(|(_, text)| text.trim().is_empty());
        if let Some((key, _)) = mute {
            return Err(format!("`{key}` says nothing"));
        }
        match &self.recommendation {
            Some(Recommendation { ending, .. }) if ![1, 2].contains(ending) => {
                Err(format!("the recommendation names ending {ending}: it is 1 or 2"))
            }
            _ => Ok(self),
        }
    }

    /// The text of the question's file.
    pub fn text(&self) -> String {
        toml::to_string_pretty(self).expect("a question serializes")
    }

    /// The sentence that is to hold after the answer, when the ending chosen says one.
    pub fn sentence(&self) -> Option<&str> {
        let ending = match self.answer.as_ref()?.choice {
            Choice::First => 0,
            Choice::Second => 1,
            Choice::Neither => return None,
        };
        self.endings[ending].says.as_deref()
    }

    /// Whether an answer takes the ending that was recommended; none when nothing was.
    pub fn follows_recommendation(&self, answer: &Answer) -> Option<bool> {
        let Recommendation { ending, .. } = self.recommendation.as_ref()?;
        Some(answer.choice.to_string() == ending.to_string())
    }

    /// What the owner is shown before they answer: the case and its endings, and nothing that tells which
    /// one the asker would choose, not even that they would choose one.
    pub fn before(&self) -> String {
        let mut shown =
            format!("About {}, from {}, asked on {}.\n\n{}\n", self.about, self.from, self.asked, self.case.trim());
        for (number, ending) in (1..).zip(&self.endings) {
            shown.push_str(&format!("\n{number}. {}\n", ending.happens.trim()));
            if let Some(says) = &ending.says {
                shown.push_str(&format!("   The entry would then say: \"{}\"\n", says.trim()));
            }
        }
        shown
    }

    /// What the owner is shown after their answer: the recommendation, where there is one.
    pub fn after(&self) -> Option<String> {
        let Recommendation { ending, because } = self.recommendation.as_ref()?;
        Some(format!("The recommendation was {ending}: {}\n", because.trim()))
    }
}

impl Said {
    /// Reads the line that the owner typed: `1`, `2`, `neither` or `not yet`, then their words.
    pub fn read(line: &str) -> Said {
        let choices = [("1", Choice::First), ("2", Choice::Second), ("neither", Choice::Neither)];
        let chosen = |(answer, choice)| after(answer, line).map(|words| Said::Chosen(choice, words));
        let not_yet = after("not yet", line).map(|_| Said::NotYet);
        choices.into_iter().find_map(chosen).or(not_yet).unwrap_or(Said::Nothing)
    }
}

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Choice::First => "1",
            Choice::Second => "2",
            Choice::Neither => "neither",
        })
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let relayed = if self.relayed { ", through an agent" } else { "" };
        write!(f, "{}, on {}{relayed}", self.choice, self.on)?;
        self.words.iter().try_for_each(|words| write!(f, ": \"{words}\""))
    }
}

/// Whether a text may name a question: a letter or a digit, then letters, digits, `.`, `_` and `-`, so that no
/// name leads out of the folder.
pub fn is_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || ['.', '_', '-'].contains(&c))
}

/// The path of a question's file, from the project's root.
pub fn path(id: &str) -> String {
    format!("{FOLDER}/{id}.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The question that `docs/reference/questions.md` gives as its example, as its asker writes it.
    fn example() -> &'static str {
        let page = include_str!("../../docs/reference/questions.md");
        let (_, from) = page.split_once("```toml\n").unwrap();
        from.split_once("```").unwrap().0
    }

    fn day(text: &str) -> Day {
        text.parse().unwrap()
    }

    fn asked() -> Question {
        Question::ask(example(), None, day("2026-12-22")).unwrap()
    }

    #[test]
    fn a_question_answered_reads_as_it_was_written() {
        let answer = Answer {
            on: day("2026-12-23"),
            choice: Choice::First,
            words: Some("I start things again \"quickly\".".into()),
            relayed: true,
            followed: Some(day("2026-12-24")),
        };
        for question in [asked(), Question { answer: Some(answer), ..asked() }] {
            assert_eq!(Question::read(&question.text()).unwrap(), question, "{}", question.text());
        }
        assert!(!asked().text().contains("answer"), "{}", asked().text());
    }

    #[test]
    fn what_is_no_question_is_refused_with_its_reason() {
        let ending = "[[ending]]\nhappens = \"It stays.\"\n";
        let recommendation = "[recommendation]\nending = 1\n";
        assert!(example().contains(recommendation), "the example recommends the first ending");
        let head = "about = \"Run\"\nfrom = \"a reader\"\ncase = \"A case.\"\n";
        let refused = |text: &str| Question::ask(text, None, day("2026-12-22")).unwrap_err();
        for (text, said) in [
            (head.to_owned(), "this one has 0"),
            (format!("{head}{ending}"), "this one has 1"),
            (format!("{head}{ending}{ending}{ending}"), "this one has 3"),
            (example().replace(recommendation, "[recommendation]\nending = 3\n"), "names ending 3"),
            (format!("{}\n[answer]\non = 2026-12-22\nchoice = \"1\"\n", example()), "answer"),
            (format!("asked = 2026-12-22\n{}", example()), "asked"),
            (format!("urgent = true\n{}", example()), "urgent"),
            (format!("{}{ending}{ending}", head.replace("A case.", " ")), "`case` says nothing"),
            (
                example().replace("says = \"A run ends once, and what it says after is refused.\"", "says = \"\""),
                "`says` says nothing",
            ),
            (format!("{head}{ending}{ending}{recommendation}because = \" \"\n"), "`because` says nothing"),
            (format!("{ending}{ending}"), "about"),
        ] {
            assert!(refused(&text).contains(said), "{said}: {}", refused(&text));
        }
        let edited = asked().text().replacen("[[ending]]", "[[ending]]\nhappens = \"More.\"\n[[ending]]", 1);
        assert!(!Question::read(&edited).unwrap_err().contains('\n'), "one line of the check");
    }

    #[test]
    fn the_recommendation_is_shown_after_the_answer_alone() {
        let (before, after) = (asked().before(), asked().after().unwrap());
        let Recommendation { because, .. } = asked().recommendation.unwrap();
        for ending in asked().endings {
            assert!(before.contains(&ending.happens) && before.contains(ending.says.as_ref().unwrap()), "{before}");
        }
        assert!(before.contains(asked().case.trim()), "{before}");
        assert!(!before.contains(&because) && !before.to_lowercase().contains("recommend"), "{before}");
        assert!(after.contains(&because) && after.contains('1'), "{after}");
        assert_eq!(Question { recommendation: None, ..asked() }.after(), None);
    }

    /// The case met on 22 December 2026: the owner took the sentence for something that the program would hold.
    #[test]
    fn a_question_says_whose_sentence_each_ending_is() {
        let endings = vec![
            Ending { happens: "The book waits.".into(), says: Some("A book waits for its reader.\n".into()) },
            Ending { happens: "The book goes back.".into(), says: None },
        ];
        let before = Question { about: "how long a book waits".into(), endings, ..asked() }.before();
        let shown = "\n1. The book waits.\n   The entry would then say: \"A book waits for its reader.\"\n\
                     \n2. The book goes back.\n";
        assert!(before.ends_with(shown), "{before}");
    }

    #[test]
    fn a_line_gives_a_choice_and_words() {
        let words = |words: &str| Some(words.to_owned());
        for (line, said) in [
            ("1", Said::Chosen(Choice::First, None)),
            ("1, I start things again quickly.\n", Said::Chosen(Choice::First, words("I start things again quickly."))),
            ("2 it depends", Said::Chosen(Choice::Second, words("it depends"))),
            ("Neither, it waits", Said::Chosen(Choice::Neither, words("it waits"))),
            ("not yet", Said::NotYet),
            ("Not yet, ask me on Monday", Said::NotYet),
            ("", Said::Nothing),
            ("12", Said::Nothing),
            ("3", Said::Nothing),
            ("yes", Said::Nothing),
            ("not", Said::Nothing),
            ("né", Said::Nothing),
        ] {
            assert_eq!(Said::read(line), said, "{line:?}");
        }
    }

    #[test]
    fn the_sentence_is_that_of_the_ending_chosen() {
        let chosen = |choice| {
            let answer = Answer { on: day("2026-12-22"), choice, words: None, relayed: false, followed: None };
            Question { answer: Some(answer), ..asked() }.sentence().map(str::to_owned)
        };
        let says = asked().endings.into_iter().map(|ending| ending.says).collect::<Vec<_>>();
        assert_eq!([chosen(Choice::First), chosen(Choice::Second)], says[..]);
        assert_eq!((chosen(Choice::Neither), asked().sentence()), (None, None));
    }

    #[test]
    fn an_id_stays_in_the_folder() {
        for id in ["run-ends-once", "2", "a.b_c", "Run"] {
            assert!(is_id(id), "{id}");
        }
        for id in ["", ".", "..", "../accepted/run", "a/b", "a\\b", "-a", ".a", "a b", "é", "a\n"] {
            assert!(!is_id(id), "{id:?}");
        }
    }
}
