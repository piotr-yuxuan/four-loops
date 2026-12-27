// SPDX-License-Identifier: EUPL-1.2
//! The simple commands of a shell's command line, as the hook reads them: their words, what they write
//! and which command of a program they run. Its words are evidence, not prevention: a command inside
//! another, such as the argument of `bash -c`, is not read.

/// One simple command of a shell command line: its words, quotes removed, and the files that
/// its output redirections write.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Simple {
    words: Vec<String>,
    outputs: Vec<String>,
}

/// What a word of a simple command is, by the operator before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Argument,
    /// The file that an output redirection writes.
    Output,
    /// What an input redirection or a here-string reads, which the command does not write.
    Input,
    /// The line that ends a heredoc's body; true for `<<-`, which takes the tabs off the
    /// start of the body's lines.
    Delimiter(bool),
}

/// The shell's operators, each before those that start it, with the role that each gives the
/// next word, or None for one that ends a simple command.
const OPERATORS: [(&str, Option<Role>); 18] = [
    ("&>>", Some(Role::Output)),
    ("<<-", Some(Role::Delimiter(true))),
    ("<<<", Some(Role::Input)),
    ("&&", None),
    ("||", None),
    ("&>", Some(Role::Output)),
    (">>", Some(Role::Output)),
    (">|", Some(Role::Output)),
    (">&", Some(Role::Output)),
    ("<<", Some(Role::Delimiter(false))),
    ("<&", Some(Role::Input)),
    (";", None),
    ("|", None),
    ("&", None),
    ("(", None),
    (")", None),
    (">", Some(Role::Output)),
    ("<", Some(Role::Input)),
];

/// The shell's reserved words that may stand before a command's name.
const RESERVED: [&str; 10] = ["!", "{", "if", "then", "else", "elif", "do", "while", "until", "time"];

/// git's options that take the next argument as their value, before its subcommand.
const GIT_VALUED: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env"];

/// A shell command line as it is read: the simple commands so far, the word being read and
/// its role, and the heredocs whose bodies start at the next line.
struct Reader {
    commands: Vec<Simple>,
    word: Option<String>,
    role: Role,
    heredocs: Vec<(String, bool)>,
}

impl Reader {
    /// Files the word being read, if any, by its role.
    fn end_word(&mut self) {
        let Some(word) = self.word.take() else { return };
        let command = self.commands.last_mut().expect("a simple command is being read");
        match self.role {
            Role::Argument => command.words.push(word),
            Role::Output => command.outputs.push(word),
            Role::Input => {}
            Role::Delimiter(tabs) => self.heredocs.push((word, tabs)),
        }
        self.role = Role::Argument;
    }

    /// Ends the word being read and the simple command.
    fn end_command(&mut self) {
        self.end_word();
        self.role = Role::Argument;
        self.commands.push(Simple::default());
    }
}

impl Simple {
    /// The simple commands of a shell command line, split on `&&`, `||`, `;`, `|`, `&`,
    /// parentheses and newlines. Words split on blanks, with single and double quotes and
    /// backslashes honoured; comments and the bodies of heredocs are left out.
    pub fn read(line: &str) -> Vec<Simple> {
        let mut reader =
            Reader { commands: vec![Simple::default()], word: None, role: Role::Argument, heredocs: Vec::new() };
        let mut at = 0;
        while let Some(c) = line[at..].chars().next() {
            if let Some((operator, role)) = OPERATORS.iter().find(|(operator, _)| line[at..].starts_with(operator)) {
                at += operator.len();
                // Digits right before a redirection name a file descriptor, not a word.
                let digits = reader
                    .word
                    .as_deref()
                    .is_some_and(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()));
                if digits && role.is_some() {
                    reader.word = None;
                }
                match role {
                    Some(role) => {
                        reader.end_word();
                        reader.role = *role;
                    }
                    None => reader.end_command(),
                }
                continue;
            }
            at += c.len_utf8();
            match c {
                ' ' | '\t' => reader.end_word(),
                '\n' => {
                    reader.end_command();
                    // Each heredoc's body runs from the next line to the line that is its delimiter;
                    // with no such line, as after the shift of `$((1<<2))`, there is no body.
                    at = reader.heredocs.drain(..).fold(at, |start, (delimiter, tabs)| {
                        let mut lines = line[start..].split_inclusive('\n').scan(start, |end, text| {
                            *end += text.len();
                            Some((*end, text))
                        });
                        let last = lines.find(|(_, text)| {
                            text.trim_end_matches(['\n', '\r']).trim_start_matches(|c| tabs && c == '\t') == delimiter
                        });
                        last.map_or(start, |(end, _)| end)
                    });
                }
                '#' if reader.word.is_none() => at += line[at..].find('\n').unwrap_or(line.len() - at),
                '\\' => {
                    // A backslash keeps the next character as it is, and joins a line to the next.
                    let next = line[at..].chars().next();
                    at += next.map_or(0, char::len_utf8);
                    if let Some(next) = next.filter(|next| *next != '\n') {
                        reader.word.get_or_insert_default().push(next);
                    }
                }
                '\'' | '"' => {
                    // The word runs on to the closing quote, which a backslash escapes in double quotes.
                    let mut escaped = false;
                    let end = (line[at..].char_indices())
                        .find(|&(_, d)| {
                            let closes = d == c && !escaped;
                            escaped = c == '"' && d == '\\' && !escaped;
                            closes
                        })
                        .map_or(line.len(), |(offset, _)| at + offset);
                    reader.word.get_or_insert_default().push_str(&line[at..end]);
                    at = line.len().min(end + 1);
                }
                _ => reader.word.get_or_insert_default().push(c),
            }
        }
        reader.end_command();
        reader.commands.retain(|command| *command != Simple::default());
        reader.commands
    }

    /// The command's name, its first word that is no assignment and no reserved word, by its last
    /// component; then its arguments.
    fn called(&self) -> (&str, Vec<&str>) {
        let mut words = self.words.iter().map(String::as_str).skip_while(|word| {
            RESERVED.contains(word)
                || word.split_once('=').is_some_and(|(name, _)| {
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
        });
        let name = words.next().map_or("", |word| word.rsplit('/').next().unwrap_or(word));
        (name, words.collect())
    }

    /// Whether the command writes a file, or into a folder, that `kept` tells of by its word.
    pub fn writes(&self, kept: impl Fn(&str) -> bool) -> bool {
        let (name, arguments) = self.called();
        // `-i` or `--in-place`, or `i` among short options before one that takes a value, of sed or of perl.
        let in_place = |word: &&str| {
            word.starts_with("--in-place")
                || word.strip_prefix('-').is_some_and(|flags| {
                    !flags.starts_with('-') && flags.chars().take_while(|c| !"eflMI".contains(*c)).any(|c| c == 'i')
                })
        };
        let any = |words: &[&str]| words.iter().any(|word| kept(word));
        let short = |word: &str, option: char| {
            word.strip_prefix('-').is_some_and(|flags| !flags.starts_with('-') && flags.contains(option))
        };
        // Into the folder that an option names, each file goes by its name, wherever it was.
        let into_folder = || arguments.iter().any(|word| short(word, 't') || word.starts_with("--target"));
        let any_name = || arguments.iter().any(|word| kept(word.rsplit('/').next().unwrap_or(word)));
        let writes = match name {
            "mv" | "cp" | "install" | "ln" if into_folder() && any_name() => true,
            "tee" | "rm" | "mv" | "touch" | "truncate" => any(&arguments),
            // Into the destination, the last operand.
            "cp" | "install" | "ln" => {
                arguments.iter().rev().find(|argument| !argument.starts_with('-')).is_some_and(|last| kept(last))
            }
            "sed" | "perl" => arguments.iter().any(in_place) && any(&arguments),
            // Its pathspecs, and the folder that `-C` or `--work-tree` runs it in, given apart
            // or after `=`; not the values of `-c`, which are no paths.
            "git" => subcommand(&arguments, &GIT_VALUED).is_some_and(|at| {
                let options = &arguments[..at];
                let apart =
                    options.windows(2).filter(|pair| matches!(pair[0], "-C" | "--work-tree")).map(|pair| pair[1]);
                let mut folders = apart.chain(options.iter().filter_map(|option| option.strip_prefix("--work-tree=")));
                // Taken off the index alone, a file stays as it is.
                let index = arguments[at] == "restore"
                    && arguments.contains(&"--staged")
                    && !arguments[at..].iter().any(|word| *word == "--worktree" || short(word, 'W'));
                matches!(arguments[at], "checkout" | "restore" | "mv" | "rm")
                    && !index
                    && (any(&arguments[at + 1..]) || folders.any(&kept))
            }),
            _ => false,
        };
        writes || self.outputs.iter().any(|output| kept(output))
    }

    /// The command of a program that this one runs and what follows it, options left out, such as `question ask an-id`
    /// for `four-loops question ask an-id`; none when it runs another program.
    pub fn runs(&self, program: &str) -> Option<Vec<&str>> {
        let (name, arguments) = self.called();
        let words = arguments.into_iter().filter(|argument| !argument.starts_with('-'));
        (name == program).then(|| words.collect())
    }
}

/// Where a program's subcommand is: the first argument that is no option and no value of one of the
/// options that take the next argument.
fn subcommand(arguments: &[&str], valued: &[&str]) -> Option<usize> {
    (0..arguments.len())
        .find(|&at| !arguments[at].starts_with('-') && (at == 0 || !valued.contains(&arguments[at - 1])))
}
