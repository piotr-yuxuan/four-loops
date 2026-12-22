//! Advice: what a word means here, told to an agent when it asks and when it names something. It speaks as
//! `docs/reference/advice.md` says, of items that have words and a folder, and it refuses nothing.

use std::fmt;
use std::path::Path;

use crate::shared::name::{position, same, words};
use crate::shared::sentence;
use crate::shared::source::{Kind, Name};

/// The remarks that one edit gets at most, and the new types that are shown their nearest items.
const REMARKS: usize = 3;
/// The items that are shown as nearest at most.
const NEAREST: usize = 3;
/// How many items hold a word that is too common to bring one of them nearer.
const COMMON: usize = 3;
/// The names that an answer shows at most.
const HOLDERS: usize = 20;
/// The remarks that an agent is asked about at once, at the end of its turn, at most.
pub const ASKED: usize = 10;

/// Something whose words have a meaning here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    /// The path from the project's root, with `/`.
    pub folder: String,
    pub purpose: String,
    /// The words to use, each with its meaning where it has one of its own.
    pub words: Vec<(String, Option<String>)>,
    /// The words to avoid, each with what to say instead and with a note, where there are some.
    pub avoided: Vec<(String, Option<String>, Option<String>)>,
    /// What else tells the item from another: its state and its actions.
    pub text: String,
    /// The file, from the project's root, whose text waits for the owner, where the item is only proposed.
    pub proposed: Option<String>,
}

/// The file in which names are added, and the folders that no item has.
#[derive(Debug, Clone, Copy)]
pub struct Edited<'a> {
    /// The paths from the project's root, with `/`.
    pub file: &'a str,
    pub syncs: &'a str,
    pub shared: &'a str,
    pub place: Place<'a>,
}

/// Where a file lies, as far as its names go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<'a> {
    /// In the folder of the item of this name, or beside it.
    Item(&'a str),
    Synchronizations,
    Shared,
    Elsewhere,
}

/// What an item says of a word. Shown, it is the line of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meaning<'a> {
    pub item: &'a Item,
    pub word: &'a str,
    /// For a word to avoid, what to say instead and the note, where there are some; none for the item's own.
    avoided: Option<(Option<&'a str>, Option<&'a str>)>,
    meaning: String,
}

/// What an agent is told of a name that it adds: whose word the name holds. Shown, it is one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    pub name: String,
    /// The path from the project's root, with `/`.
    file: String,
    pub item: String,
    pub word: String,
    /// Whether the item avoids the word, rather than owns it.
    pub avoided: bool,
    said: String,
}

/// What an edit is told: its remarks, then the nearest items of its new types. Shown, one line for each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Advice {
    pub remarks: Vec<Remark>,
    nearest: Vec<String>,
}

/// A name of the code, with its file and the item in whose folder that lies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub file: String,
    pub item: Option<String>,
    pub name: Name,
}

impl Item {
    /// A line that says this of the item, marked where the item is not the owner's word yet.
    fn line(&self, said: &str) -> String {
        let line = format!("*{}* ({}/){said}", self.name, self.folder);
        match &self.proposed {
            None => line,
            Some(file) => format!("only proposed: {line}; its text waits for the owner in {file}"),
        }
    }
}

impl Meaning<'_> {
    /// What the item does with the word, up to the meaning: `avoids *result* and says *outcome*:`, where
    /// `and` joins its two halves.
    fn verb(&self, and: &str) -> String {
        let word = self.word;
        match self.avoided {
            None => format!("owns *{word}*:"),
            Some((None, None)) => format!("avoids *{word}*; *{}*:", self.item.name),
            Some((None, Some(note))) => format!("avoids *{word}*: {note}; *{}*:", self.item.name),
            Some((Some(instead), None)) => format!("avoids *{word}*{and} *{instead}*:"),
            Some((Some(instead), Some(note))) => format!("avoids *{word}*{and} *{instead}*, {note}:"),
        }
    }

    /// The remark on a name that holds the word.
    fn remark(&self, name: &Name, edited: Edited) -> Remark {
        let Item { name: item, folder, .. } = self.item;
        let (meaning, Edited { file, syncs, .. }) = (&self.meaning, edited);
        let said = match self.avoided {
            Some(_) => format!(
                "{} {meaning} ({folder}/). Keep the name only if it means something else here.",
                self.verb(" and says")
            ),
            None => format!(
                "{meaning} ({folder}/). If it means that, it belongs in {folder}/ or, for a reaction, in {syncs}/; \
                 if it means something else, choose another word."
            ),
        };
        Remark {
            name: name.name.clone(),
            file: file.to_owned(),
            item: item.clone(),
            word: self.word.to_owned(),
            avoided: self.avoided.is_some(),
            said,
        }
    }
}

impl fmt::Display for Meaning<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.item.line(&format!(" {} {}", self.verb(", says"), self.meaning)))
    }
}

impl fmt::Display for Remark {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Remark { name, file, item, word, avoided, said } = self;
        let speaks = match avoided {
            true => format!(": *{item}*"),
            false if same(&words(word), &words(item)) => format!(" holds the name of the concept *{item}*:"),
            false => format!(": *{word}* is a word of *{item}*:"),
        };
        write!(f, "`{name}` ({file}){speaks} {said}")
    }
}

impl fmt::Display for Advice {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let remarks = self.remarks.iter().map(Remark::to_string);
        f.write_str(&remarks.chain(self.nearest.iter().cloned()).collect::<Vec<_>>().join("\n"))
    }
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Holder { file, item, name } = self;
        let within = item.as_ref().map_or_else(String::new, |item| format!(", in {item}"));
        write!(f, "{file}:{}: {} ({}{within})", name.line, name.name, name.kind.word())
    }
}

impl Advice {
    /// Whether there is nothing to tell.
    pub fn is_silent(&self) -> bool {
        self.remarks.is_empty() && self.nearest.is_empty()
    }
}

/// Advises on the names that an edit adds, the file's own included when the file is new. A purpose that one line
/// quotes is not quoted again by those that follow.
pub fn advise(items: &[Item], edited: Edited, added: &[Name]) -> Advice {
    let mut advice = Advice { remarks: remarks(items, edited, added), nearest: Vec::new() };
    let types = added.iter().map(|name| (name, nearest(items, edited.place, name)));
    for (name, nearest) in types.filter(|(_, nearest)| !nearest.is_empty()).take(REMARKS) {
        let told = advice.to_string();
        let line = |item: &Item| match told.contains(&sentence::first(&item.purpose)) {
            true => format!("*{}* ({}/)", item.name, item.folder),
            false => near_line(item),
        };
        let nearest: Vec<String> = nearest.into_iter().map(line).collect();
        advice.nearest.push(format!(
            "`{}` is a new type; the concepts nearest to it: {}. Say in your answer, in one line, whether it is one \
             of them, a kind of one, a part of one, or none.",
            name.name,
            nearest.join("; ")
        ));
    }
    advice
}

/// The remarks on the names that an edit adds, those on words to avoid first: one for each item whose word a
/// name holds, unless it stands where the item's own words belong. A function gets none: read in two real
/// histories, no remark on a function's name was right.
pub fn remarks(items: &[Item], edited: Edited, added: &[Name]) -> Vec<Remark> {
    let speaks = |meaning: &Meaning| match edited.place {
        _ if meaning.avoided.is_some() => true,
        Place::Item(item) => item != meaning.item.name,
        Place::Synchronizations | Place::Shared => false,
        Place::Elsewhere => true,
    };
    // The folder that the file's name stands for, when it stands for one: `src/run/mod.rs`, or `src/run.rs`.
    let file = Path::new(edited.file);
    let within = file.file_stem().is_some_and(|stem| stem == "mod" || stem == "__init__");
    let folder = if within { file.parent().unwrap_or(file).to_owned() } else { file.with_extension("") };
    let mut declared = items.iter().map(|item| item.folder.as_str()).chain([edited.syncs, edited.shared]);
    let declared = declared.any(|declared| folder == Path::new(declared));
    let mut told: Vec<Vec<String>> = Vec::new();
    let mut remarks = Vec::new();
    for name in added.iter().filter(|name| name.kind != Kind::Function) {
        let phrase = words(&name.name);
        if !(declared && name.kind == Kind::File) && !told.iter().any(|earlier| same(earlier, &phrase)) {
            let meanings = items.iter().filter_map(|item| meant(item, &phrase)).filter(speaks);
            remarks.extend(meanings.map(|meaning| meaning.remark(name, edited)));
            told.push(phrase);
        }
    }
    remarks.sort_by_key(|remark| !remark.avoided);
    remarks.truncate(REMARKS);
    remarks
}

/// The items nearest to a new type, by the words that its name and its fields share with them, the nearest
/// first; none for a name that is no type, and never the item in whose folder the type lies.
pub fn nearest<'a>(items: &'a [Item], place: Place, added: &Name) -> Vec<&'a Item> {
    if !added.kind.is_type() {
        return Vec::new();
    }
    let given = added.fields.iter().fold(words(&added.name), |given, field| [given, words(field)].concat());
    let mut near = near(items, &given, 2);
    near.retain(|item| place != Place::Item(&item.name));
    near.truncate(NEAREST);
    near
}

/// The items that share some of these words, `least` of them or more, in their name, their words, their
/// state or their actions, the nearest first. A word that many items hold counts for nothing.
fn near<'a>(items: &'a [Item], given: &[String], least: usize) -> Vec<&'a Item> {
    let holds = |item: &Item| -> Vec<String> {
        let avoided = item.avoided.iter().map(|(word, ..)| word);
        let texts = [&item.name, &item.text].into_iter().chain(item.words.iter().map(|(word, _)| word)).chain(avoided);
        texts.flat_map(|text| words(text)).collect()
    };
    let held: Vec<(&Item, Vec<String>)> = items.iter().map(|item| (item, holds(item))).collect();
    let same = |one: &String, other: &String| same(std::slice::from_ref(one), std::slice::from_ref(other));
    let mut shared = vec![0; items.len()];
    for (at, word) in given.iter().enumerate() {
        let holders: Vec<usize> =
            (0..held.len()).filter(|&at| held[at].1.iter().any(|held| same(held, word))).collect();
        if holders.len() < COMMON && !given[..at].iter().any(|earlier| same(earlier, word)) {
            holders.into_iter().for_each(|at| shared[at] += 1);
        }
    }
    let mut near: Vec<(usize, &Item)> = shared.into_iter().zip(items).filter(|(shared, _)| *shared >= least).collect();
    near.sort_by_key(|(shared, _)| std::cmp::Reverse(*shared));
    near.into_iter().map(|(_, item)| item).collect()
}

/// The line of an item that is near.
fn near_line(item: &Item) -> String {
    item.line(&format!(": {}", sentence::first(&item.purpose)))
}

/// What a word or a phrase means here: one meaning for each item that has a word in it.
pub fn asked<'a>(items: &'a [Item], phrase: &str) -> Vec<Meaning<'a>> {
    let phrase = words(phrase);
    items.iter().filter_map(|item| meant(item, &phrase)).collect()
}

/// What an item says of the first of its words that a phrase holds: one to avoid before one of its own.
fn meant<'a>(item: &'a Item, phrase: &[String]) -> Option<Meaning<'a>> {
    let held = |word: &str| position(phrase, &words(word)).is_some();
    let own = |word: &str| {
        let bullet = item.words.iter().find(|(own, _)| position(&words(word), &words(own)).is_some());
        bullet.and_then(|(_, meaning)| meaning.clone()).unwrap_or_else(|| sentence::first(&item.purpose))
    };
    if let Some((word, instead, note)) = item.avoided.iter().find(|(word, ..)| held(word)) {
        let meaning = own(instead.as_deref().unwrap_or(&item.name));
        return Some(Meaning { item, word, avoided: Some((instead.as_deref(), note.as_deref())), meaning });
    }
    let mut words = item.words.iter().map(|(word, _)| word.as_str()).chain([item.name.as_str()]);
    let word = words.find(|word| held(word))?;
    Some(Meaning { item, word, avoided: None, meaning: own(word) })
}

/// The whole answer to an agent that asks a word or a phrase: what it means here, which of the code's names
/// hold it and, when there is neither, the items that are nearest.
pub fn answer(items: &[Item], phrase: &str, names: &[Holder]) -> String {
    let given = words(phrase);
    let holders: Vec<&Holder> =
        names.iter().filter(|holder| position(&words(&holder.name.name), &given).is_some()).collect();
    let mut lines: Vec<String> = asked(items, phrase).iter().map(Meaning::to_string).collect();
    if !holders.is_empty() {
        lines.push("names that hold it:".into());
        lines.extend(holders.iter().take(HOLDERS).map(|holder| holder.to_string()));
    }
    if holders.len() > HOLDERS {
        lines.push(format!("and {} more", holders.len() - HOLDERS));
    }
    if lines.is_empty() {
        let near = near(items, &given, 1);
        let end = if near.is_empty() { "" } else { "; the concepts nearest to it:" };
        lines.push(format!("no concept and no name holds *{phrase}*{end}"));
        lines.extend(near.into_iter().take(NEAREST).map(near_line));
    }
    lines.join("\n")
}

/// Every name that is given, one line for each: where it stands, what it is, the name, then its item or `-`.
pub fn list(names: &[Holder]) -> String {
    let line = |Holder { file, item, name }: &Holder| {
        let item = item.as_deref().unwrap_or("-");
        format!("{file}:{} {} {} {item}\n", name.line, name.kind.word(), name.name)
    };
    names.iter().map(line).collect()
}

/// What an agent is asked at the end of its turn, when `standing` remarks still stand: these, each as it was given
/// and with the command that says why its name stays, and how many more there are.
pub fn follow_up(standing: usize, asked: &[(String, String)]) -> String {
    let mut lines = vec![match standing {
        1 => "1 remark still stands. Rename it, or say why it stays:".to_owned(),
        _ => format!("{standing} remarks still stand. For each, rename it, or say why it stays:"),
    }];
    lines.extend(asked.iter().flat_map(|(remark, command)| [remark.clone(), command.clone()]));
    if standing > asked.len() {
        lines.push(format!("and {} more", standing - asked.len()));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
