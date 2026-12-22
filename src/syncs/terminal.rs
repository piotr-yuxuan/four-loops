//! The owner's terminal, where they accept and answer: what they are shown, and the line that they type.

use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;

use super::command_line::Stop;

/// Refuses, unless a person types at a terminal, as who may run a command says.
pub fn attended(who: &str) -> Result<(), Stop> {
    if std::io::stdin().is_terminal() { Ok(()) } else { Err(Stop::Refused(who.to_owned())) }
}

/// Prints a text to whoever is to judge it. A character that the terminal would obey, or that shows nothing or
/// reorders a line, could hide what they judge: it is written as `\u{1b}`. The end of a line is `\n` or `\r\n`.
pub fn show(text: &str) {
    let hides = |c: char| {
        (c.is_control() && !['\n', '\t'].contains(&c))
            || matches!(c, '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
    };
    let seen = |c: char| if hides(c) { c.escape_unicode().to_string() } else { c.to_string() };
    print!("{}", text.replace("\r\n", "\n").chars().map(seen).collect::<String>());
}

/// Asks for a line, at a prompt at the start of one, and gives it; none at the end of the input.
pub fn ask() -> Result<Option<String>, String> {
    let fails = |error: std::io::Error| format!("the terminal: {error}");
    print!("> ");
    std::io::stdout().flush().map_err(fails)?;
    let mut line = Vec::new();
    std::io::stdin().lock().read_until(b'\n', &mut line).map_err(fails)?;
    if !line.ends_with(b"\n") {
        println!();
    }
    Ok(Some(String::from_utf8_lossy(&line).into_owned()).filter(|line| !line.is_empty()))
}

/// A text as one word of a shell's command line.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The whole command that runs four-loops with these arguments on the project of this root, from any folder.
pub fn command(root: &Path, arguments: &str) -> String {
    format!("cd {} && four-loops {arguments}", quoted(&root.to_string_lossy()))
}
