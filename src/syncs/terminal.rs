// SPDX-License-Identifier: EUPL-1.2
//! The owner's terminal, where they accept and answer: what they are shown, and the line that they type.

use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;

use rustix::termios::{QueueSelector, tcflush};

use super::command_line::Stop;

/// Refuses, unless a person types at a terminal, as who may run a command says.
pub fn attended(who: &str) -> Result<(), Stop> {
    if std::io::stdin().is_terminal() { Ok(()) } else { Err(Stop::Refused(who.to_owned())) }
}

/// Prints a text to whoever is to judge it, with nothing hidden.
pub fn show(text: &str) {
    print(&escaped(text));
}

/// Prints a text as it is. Whoever reads the output may close it before the end, as `head` does, which is no error:
/// the rest is for nobody. Any other error of writing panics, as that of `print!` does.
pub fn print(text: &str) {
    match std::io::stdout().write_all(text.as_bytes()) {
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
        written => written.expect("standard output takes what is shown"),
    }
}

/// A text as a terminal is to have it. A character that the terminal would obey, or that shows nothing or
/// reorders a line, could hide what the reader judges: it is written as `\u{1b}`. These are the control
/// characters but the newline and the tab, what Unicode lists as `Default_Ignorable_Code_Point`, the separators
/// U+2028 and U+2029, the marks of direction and those of annotations. The end of a line is `\n` or `\r\n`.
pub fn escaped(text: &str) -> String {
    let hides = |c: char| {
        let listed = matches!(c,
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
            | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}');
        listed || (c.is_control() && !['\n', '\t'].contains(&c))
    };
    let seen = |c: char| if hides(c) { c.escape_unicode().to_string() } else { c.to_string() };
    text.replace("\r\n", "\n").chars().map(seen).collect()
}

/// Asks for a line, at a prompt at the start of one, and gives it; none at the end of the input. What was typed
/// before the prompt is thrown away: it cannot answer a text that was not shown yet.
pub fn ask() -> Result<Option<String>, String> {
    let fails = |error: std::io::Error| format!("the terminal: {error}");
    tcflush(std::io::stdin(), QueueSelector::IFlush).map_err(|error| fails(error.into()))?;
    print("> ");
    std::io::stdout().flush().map_err(fails)?;
    let mut line = Vec::new();
    std::io::stdin().lock().read_until(b'\n', &mut line).map_err(fails)?;
    if !line.ends_with(b"\n") {
        print("\n");
    }
    Ok(Some(String::from_utf8_lossy(&line).into_owned()).filter(|line| !line.is_empty()))
}

/// A text as one word of a shell's command line.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The same without the quotes, where a shell reads nothing in the text.
pub fn word(text: &str) -> String {
    let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c));
    if plain { text.to_owned() } else { quoted(text) }
}

/// The whole command that runs four-loops with these arguments on the project of this root, from any folder.
pub fn command(root: &Path, arguments: &str) -> String {
    format!("cd {} && four-loops {arguments}", quoted(&root.to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_loses_its_quotes_only_where_a_shell_reads_nothing_in_it() {
        for plain in ["src/run.EndsOnce", "shelf-1", "import_result"] {
            assert_eq!(word(plain), plain);
        }
        for (read, shown) in [("", "''"), ("a job", "'a job'"), ("a*", "'a*'"), ("$a", "'$a'"), ("it's", r"'it'\''s'")]
        {
            assert_eq!(word(read), shown);
        }
    }
}
