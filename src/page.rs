//! The page of concepts: the words of the stores of a file or a folder, what each means, the
//! words to avoid with what to say instead, and what is done in each concept's home.
//!
//! `four-loops concepts` prints it whole, and the hook gives it to an agent at the start of a
//! session, within what Claude Code lets a hook say. It reads the stores and no code.

use std::path::Path;

use crate::records::{Decision, DecisionStatus};
use crate::store::{self, Binding, Stores};
use crate::translation::Entry;

/// How the page opens: what it is for, in the words of an instruction.
const OPENING: &str = "# The words of this project\n\n\
    Use these words for what they mean here: in names, comments and conversation. \
    A word to avoid gives way to the concept's own name, or to the words in brackets. Before \
    changing what a concept means, read its entry and propose a ruling, which the owner accepts.\n";

/// How much the page says of each concept beyond its word and the words to avoid, each more than
/// the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Detail {
    Words,
    /// What the concept means, and its entry's file.
    Meanings,
    /// The functions of its home too, by name.
    Functions,
    /// And what each function does.
    Whole,
}

/// The page of the stores of a file or a folder, by its path from the project's root; an error
/// when the lock or the homes do not read.
pub fn whole(stores: &Stores, path: &str) -> Result<String, String> {
    written(stores, path, Detail::Whole)
}

/// The page with the most detail that `limit` characters hold. No word is ever left out, so that
/// a page of words alone may be longer.
pub fn within(stores: &Stores, path: &str, limit: usize) -> Result<String, String> {
    let mut page = String::new();
    for detail in [Detail::Whole, Detail::Functions, Detail::Meanings, Detail::Words] {
        page = written(stores, path, detail)?;
        if page.chars().count() <= limit {
            break;
        }
    }
    Ok(page)
}

fn written(stores: &Stores, path: &str, detail: Detail) -> Result<String, String> {
    stores.root().lock()?;
    let mut page = OPENING.to_owned();
    if detail < Detail::Whole {
        page += "\nThis page is shortened: `four-loops concepts` prints it whole.\n";
    }
    if stores.root().frozen()? {
        page += "\nThe store is frozen: its words stand while the code is written. Record a need that the code \
                 finds with `four-loops decision new` or `four-loops difference new`.\n";
    }
    let (decisions, _) = stores.root().records::<Decision>("decisions", |d| &d.id);
    let proposed = decisions.iter().filter(|d| d.proposed());
    let proposed: Vec<String> = proposed.map(|d| format!("- {}: {}\n", d.id, d.title)).collect();
    if !proposed.is_empty() {
        page += &format!("\nProposed, and not accepted by the owner yet:\n\n{}", proposed.concat());
    }
    let retired = decisions.iter().filter(|d| d.status == DecisionStatus::Accepted).flat_map(|d| &d.retires);
    let retired = retired.map(|r| match &r.replaced_by {
        Some(by) => format!("{} (say {by})", r.name),
        None => r.name.clone(),
    });
    let retired: Vec<String> = retired.collect();
    if !retired.is_empty() {
        page += &format!("\nRetired names, which no new name uses: {}.\n", retired.join(", "));
    }
    let read = stores.of(path);
    for (folder, store) in &read {
        page += &format!("\n## {}/\n\n", Path::new(folder).join(store::DIR).display());
        let code = stores.code(folder)?;
        let (entries, unread) = store.entries();
        for (file, _) in unread {
            page += &format!("- {file} does not read, and its word is missing here: `four-loops check` says why.\n");
        }
        for (file, entry) in entries {
            page += &concept(&file, &entry, code.concept.get(&entry.front.concept), detail);
        }
    }
    let below: Vec<String> = (stores.all())
        .filter(|(folder, _)| store::covers(path, folder) && !read.iter().any(|(at, _)| at == folder))
        .map(|(folder, _)| format!("- `four-loops concepts {folder}`\n"))
        .collect();
    if !below.is_empty() {
        page += &format!("\n## Words of their own\n\nBefore working in one of these folders:\n\n{}", below.concat());
    }
    Ok(page)
}

/// A concept's lines: its word, what it means, the words to avoid and its entry's file; then what
/// is done in its home.
fn concept(file: &str, entry: &Entry, binding: Option<&Binding>, detail: Detail) -> String {
    let name = &entry.front.concept;
    let avoided: Vec<String> = entry.avoided().collect();
    let avoid = if avoided.is_empty() { String::new() } else { format!(" Avoid: {}.", avoided.join(", ")) };
    if detail == Detail::Words {
        return format!("- **{name}**.{avoid}\n");
    }
    let mut lines = format!("- **{name}**: {}{avoid} [{file}]\n", entry.summary());
    let home = binding.filter(|binding| detail > Detail::Meanings && !binding.operations.is_empty());
    if let Some(binding) = home {
        lines += &match detail {
            Detail::Whole => binding.operations.iter().map(|operation| format!("  - {operation}\n")).collect(),
            _ => format!("  - Done by: {}\n", binding.functions().collect::<Vec<_>>().join(", ")),
        };
    }
    lines
}
