//! A wordnet, read for the authors of concepts: the senses of a word, each with its part of
//! speech, its definition and its synonyms. The hook, the sweep and `check` never read one;
//! the command `four-loops wordnet` does, to inspire the words that an entry avoids.
//!
//! The file is in WN-LMF, the Global Wordnet Association's XML format, plain or gzipped, and
//! untrusted: quick-xml reads it as a stream, fetches no DTD and resolves only XML's
//! predefined entities, and `Wordnet::read` refuses a file without WN-LMF's shape. Its
//! identifiers stay in this module.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use flate2::bufread::GzDecoder;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesRef, BytesStart, Event};

/// A wordnet of one lexicon: each written form's senses, and each sense's synset.
pub struct Wordnet {
    /// The lexicon's name and version, by which the output credits it.
    pub label: String,
    pub version: String,
    /// Each written form, case folded, with the identifiers of its synsets in file order.
    words: HashMap<String, Vec<String>>,
    synsets: HashMap<String, Synset>,
}

/// One sense of a word: its part of speech, its definition, and its synonyms as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sense {
    pub part_of_speech: String,
    pub definition: String,
    pub synonyms: Vec<String>,
}

/// A synset: its part of speech, its first definition, and its members, which name entries
/// while the file is read and are their written forms once it is.
struct Synset {
    part_of_speech: String,
    definition: String,
    members: Vec<String>,
}

/// What the reading of a WN-LMF stream holds between its events. Each method takes one kind
/// of event, so that each stays simple; `finish` resolves what the events named.
#[derive(Default)]
struct Reading {
    root: bool,
    lexicons: usize,
    credit: Option<(String, String)>,
    /// The entry being read: its identifier, its written form and its senses' synsets.
    entry: Option<(String, String, Vec<String>)>,
    /// Each entry's written form, by its identifier.
    written: HashMap<String, String>,
    words: HashMap<String, Vec<String>>,
    synset: Option<(String, Synset)>,
    synsets: HashMap<String, Synset>,
    /// The text of the definition being read.
    definition: Option<String>,
}

/// The attribute `name` of an element, its entities resolved, or why it is missing.
fn attribute(element: &BytesStart, name: &str) -> Result<String, String> {
    let element_name = || element.name().as_ref().to_owned();
    let found = element.try_get_attribute(name).map_err(|error| error.to_string())?;
    let found = found.ok_or_else(|| format!("is not WN-LMF: a `{}` without `{name}`", element_name()))?;
    let value = found.normalized_value(XmlVersion::Implicit1_0).map_err(|error| error.to_string())?;
    Ok(value.into_owned())
}

impl Reading {
    /// An element opened: the root must be `LexicalResource`; a lexicon must say its label,
    /// version and licence; entries, lemmas, senses and synsets must say what they name.
    fn open(&mut self, element: &BytesStart) -> Result<(), String> {
        let name = element.name();
        if !self.root {
            self.root = name.as_ref() == "LexicalResource";
            let root = name.as_ref().to_owned();
            return if self.root { Ok(()) } else { Err(format!("is not WN-LMF: its root is `{root}`")) };
        }
        match name.as_ref() {
            "Lexicon" => {
                self.lexicons += 1;
                attribute(element, "license")?;
                self.credit = Some((attribute(element, "label")?, attribute(element, "version")?));
            }
            "LexicalEntry" => self.entry = Some((attribute(element, "id")?, String::new(), Vec::new())),
            "Lemma" => {
                let written = attribute(element, "writtenForm")?;
                attribute(element, "partOfSpeech")?;
                self.entry.iter_mut().for_each(|entry| entry.1.clone_from(&written));
            }
            "Sense" => {
                let synset = attribute(element, "synset")?;
                self.entry.iter_mut().for_each(|entry| entry.2.push(synset.clone()));
            }
            "Synset" => {
                let (id, part_of_speech) = (attribute(element, "id")?, attribute(element, "partOfSpeech")?);
                let members = attribute(element, "members")?.split_whitespace().map(str::to_owned).collect();
                self.synset = Some((id, Synset { part_of_speech, definition: String::new(), members }));
            }
            "Definition" => self.definition = Some(String::new()),
            _ => {}
        }
        Ok(())
    }

    /// Text, kept only inside a definition.
    fn text(&mut self, text: &str) {
        self.definition.iter_mut().for_each(|definition| definition.push_str(text));
    }

    /// A reference to a character or to one of XML's predefined entities, in text.
    fn reference(&mut self, reference: &BytesRef) -> Result<(), String> {
        let text = match reference.resolve_char_ref().map_err(|error| error.to_string())? {
            Some(character) => character.to_string(),
            None => quick_xml::escape::resolve_predefined_entity(reference)
                .ok_or_else(|| format!("is not WN-LMF: an entity `&{};` that XML does not predefine", &**reference))?
                .to_owned(),
        };
        self.text(&text);
        Ok(())
    }

    /// An element closed: an entry or a synset is kept, and a synset's first definition.
    fn close(&mut self, name: &str) {
        match name {
            "LexicalEntry" => {
                if let Some((id, written, synsets)) = self.entry.take() {
                    self.words.entry(written.to_lowercase()).or_default().extend(synsets);
                    self.written.insert(id, written);
                }
            }
            "Synset" => self.synset.take().into_iter().for_each(|(id, synset)| drop(self.synsets.insert(id, synset))),
            "Definition" => {
                let definition = self.definition.take().unwrap_or_default();
                let synset = self.synset.as_mut().map(|(_, synset)| synset).filter(|s| s.definition.is_empty());
                synset.into_iter().for_each(|synset| synset.definition = definition.trim().to_owned());
            }
            _ => {}
        }
    }

    /// The wordnet that the events gave: one lexicon, each member an entry, each sense a synset.
    fn finish(self) -> Result<Wordnet, String> {
        let (label, version) = (self.credit.clone())
            .filter(|_| self.lexicons == 1)
            .ok_or_else(|| format!("is not WN-LMF of one lexicon: it holds {}", self.lexicons))?;
        let mut synsets = HashMap::new();
        for (id, synset) in self.synsets {
            let resolve = |member: &String| {
                let named = self.written.get(member).cloned();
                named.ok_or_else(|| format!("is not WN-LMF: the synset `{id}` names `{member}`, which no entry is"))
            };
            let members = synset.members.iter().map(resolve).collect::<Result<Vec<_>, _>>()?;
            synsets.insert(id, Synset { members, ..synset });
        }
        let senses = self.words.iter().flat_map(|(word, ids)| ids.iter().map(move |id| (word, id)));
        if let Some((word, id)) = senses.into_iter().find(|(_, id)| !synsets.contains_key(*id)) {
            return Err(format!("is not WN-LMF: `{word}` has a sense of `{id}`, which no synset is"));
        }
        Ok(Wordnet { label, version, words: self.words, synsets })
    }
}

impl Wordnet {
    /// Reads a WN-LMF file, gzipped when its first two bytes are gzip's, whatever its name.
    /// It reads when its root is `LexicalResource` holding exactly one `Lexicon` with a
    /// `label`, a `version` and a `license`; each `LexicalEntry` has a `Lemma` with a
    /// `writtenForm` and a `partOfSpeech`, and `Sense` elements naming a `synset`; each
    /// `Synset` has an `id`, a `partOfSpeech` and `members`, which name entries, and its first
    /// `Definition` is kept. Any other file is an error that names it.
    pub fn read(path: &Path) -> Result<Wordnet, String> {
        let at = |error: String| format!("{}: {error}", path.display());
        let mut file = BufReader::new(File::open(path).map_err(|error| at(error.to_string()))?);
        let gzipped = file.fill_buf().map_err(|error| at(error.to_string()))?.starts_with(&[0x1f, 0x8b]);
        let stream: Box<dyn BufRead> =
            if gzipped { Box::new(BufReader::new(GzDecoder::new(file))) } else { Box::new(file) };
        let mut reader = quick_xml::Reader::from_reader(stream);
        let (mut reading, mut buffer) = (Reading::default(), Vec::new());
        loop {
            let event = reader.read_event_into(&mut buffer).map_err(|error| at(error.to_string()))?;
            match event {
                Event::Start(element) => reading.open(&element).map_err(at)?,
                Event::Empty(element) => {
                    reading.open(&element).map_err(at)?;
                    reading.close(element.name().as_ref());
                }
                Event::End(element) => reading.close(element.name().as_ref()),
                Event::Text(text) => reading.text(&text.xml10_content()),
                Event::GeneralRef(reference) => reading.reference(&reference).map_err(at)?,
                Event::Eof => break,
                _ => {}
            }
            buffer.clear();
        }
        reading.finish().map_err(at)
    }

    /// The senses of a word or a phrase, case folded, in the file's order of its entries and
    /// of their senses, each once; none for a word that the wordnet lacks. A sense's synonyms
    /// are its members but the word itself, each once, in the synset's order.
    pub fn senses(&self, word: &str) -> Vec<Sense> {
        let word = word.to_lowercase();
        let mut seen = HashSet::new();
        let ids = self.words.get(&word).into_iter().flatten().filter(|id| seen.insert(*id));
        let synsets = ids.filter_map(|id| self.synsets.get(id));
        synsets
            .map(|synset| {
                let mut named = HashSet::new();
                let others = synset.members.iter().filter(|member| member.to_lowercase() != word);
                Sense {
                    part_of_speech: synset.part_of_speech.clone(),
                    definition: synset.definition.clone(),
                    synonyms: others.filter(|member| named.insert(*member)).cloned().collect(),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wordnet.xml");

    fn sense(part_of_speech: &str, definition: &str, synonyms: &[&str]) -> Sense {
        Sense {
            part_of_speech: part_of_speech.into(),
            definition: definition.into(),
            synonyms: synonyms.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    #[test]
    fn a_word_reads_its_senses_in_file_order_with_definitions_and_synonyms() {
        let wordnet = Wordnet::read(Path::new(FIXTURE)).unwrap();
        assert_eq!((wordnet.label.as_str(), wordnet.version.as_str()), ("Synthetic Wordnet", "1"));
        let expected = [
            sense("n", "a named set of rows, as a query reads it", &["table", "dataset"]),
            sense("n", "a person connected to another by blood & marriage, or kin's kin", &["relative", "kinsman"]),
        ];
        assert_eq!(wordnet.senses("RELATION"), expected);
        assert_eq!(wordnet.senses("base relation"), [sense("n", "a relation that no write fills", &["source table"])]);
        assert_eq!(wordnet.senses("lonely"), [sense("a", "standing alone", &[])]);
        assert!(wordnet.senses("absent").is_empty());
    }

    /// A folder of the run's temporary folder, with `files` written in it.
    fn written(files: &[(&str, &[u8])]) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        for (name, content) in files {
            std::fs::write(folder.path().join(name), content).unwrap();
        }
        folder
    }

    #[test]
    fn a_gzipped_file_is_told_by_its_bytes_not_its_name() {
        let plain = std::fs::read(FIXTURE).unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&plain).unwrap();
        let gzipped = encoder.finish().unwrap();
        let folder = written(&[("wordnet.xml", &gzipped), ("wordnet.xml.gz", &plain)]);
        for name in ["wordnet.xml", "wordnet.xml.gz"] {
            let wordnet = Wordnet::read(&folder.path().join(name)).unwrap();
            assert_eq!(wordnet.senses("edge").len(), 1, "{name}");
        }
    }

    #[test]
    fn a_file_that_is_not_wn_lmf_is_an_error_naming_it() {
        let lexicon = |attributes: &str, body: &str| {
            format!("<LexicalResource><Lexicon id=\"x\" {attributes}>{body}</Lexicon></LexicalResource>")
        };
        let credit = "label=\"L\" version=\"1\" license=\"https://example.invalid\"";
        let entry = "<LexicalEntry id=\"e\"><Lemma writtenForm=\"w\" partOfSpeech=\"n\"/><Sense id=\"s\" synset=\"y\"/></LexicalEntry>";
        let cases = [
            ("<html/>".to_owned(), "its root is `html`"),
            (
                format!("<LexicalResource><Lexicon id=\"a\" {credit}/><Lexicon id=\"b\" {credit}/></LexicalResource>"),
                "it holds 2",
            ),
            (lexicon("label=\"L\" version=\"1\"", ""), "without `license`"),
            (
                lexicon(credit, &format!("{entry}<Synset id=\"y\" partOfSpeech=\"n\" members=\"e ghost\"/>")),
                "`ghost`, which no entry is",
            ),
            (lexicon(credit, entry), "a sense of `y`, which no synset is"),
        ];
        for (text, reason) in cases {
            let folder = written(&[("odd.xml", text.as_bytes())]);
            let path = folder.path().join("odd.xml");
            let error = Wordnet::read(&path).err().unwrap_or_else(|| panic!("read: {text}"));
            assert!(error.starts_with(&path.display().to_string()) && error.contains(reason), "{error}");
        }
    }
}
