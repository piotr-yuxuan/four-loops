//! `four-loops wordnet <word>`: a word looked up in the wordnet that `FOUR_LOOPS_WORDNET`
//! names, to inspire the author of a concept, printed as `docs/reference/commands.md` gives
//! it. The wordnet is the synthetic fixture; the variable is set through the shell, as a
//! reader of the documentation would set it.

mod common;

use common::{Project, Run};

const WORDNET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wordnet.xml");

/// Relation, which avoids `dataset` as a string.
const RELATION: &str = "+++\nconcept = \"Relation\"\ntier = \"kernel\"\navoid = [\"dataset\"]\n+++\n\n\
    # Relation\n\nA named set of rows.\n";

/// Edge, which avoids `link` as a table.
const EDGE: &str = "+++\nconcept = \"Edge\"\ntier = \"kernel\"\navoid = [{ word = \"link\", use = [\"edge\"] }]\n\
    +++\n\n# Edge\n\nA pair of columns.\n";

/// Six names that hold `table` and that an `avoid` would judge: a struct, a field, a variant,
/// a function in the plural, a function that a trait declares, and a struct that holds the
/// phrase `source table`, its only name. And four that it would
/// not: a local, a parameter, the member of a trait implementation, and test code.
const SOURCE: &str = "pub struct TableName {\n    pub table: u8,\n}\n\n\
    pub enum Shape {\n    Table,\n    Graph,\n}\n\n\
    pub fn tables() -> u8 {\n    let table = 1;\n    table\n}\n\n\
    pub fn widen(table: u8) -> u8 {\n    table\n}\n\n\
    pub trait Laid {\n    fn laid_table(&self);\n}\n\n\
    impl Laid for TableName {\n    fn laid_table(&self) {}\n}\n\n\
    pub struct SourceTable;\n\n\
    #[cfg(test)]\nmod tests {\n    fn table_fixture() {}\n}\n";

/// The line that ends every look-up.
const CLOSING: &str =
    "The hook judges only the words that entries list under `avoid`, which `four-loops write` changes.\n";

/// A project whose store four-loops made and recorded, with Relation and Edge, and the code
/// of `SOURCE`, committed.
fn project() -> Project {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/relation.en-GB.md", RELATION);
    project.write(".concepts/edge.en-GB.md", EDGE);
    project.ok(&["adopt"]);
    project.write("src/lib.rs", SOURCE);
    project.commit("Store and code");
    project
}

/// `four-loops wordnet <word>`, with the fixture as the wordnet.
fn look_up(project: &Project, word: &str) -> Run {
    project.shell(&format!("FOUR_LOOPS_WORDNET='{WORDNET}' four-loops wordnet '{word}'"))
}

/// The standard output of a look-up that succeeds.
#[track_caller]
fn printed(project: &Project, word: &str) -> String {
    let run = look_up(project, word);
    assert_eq!(run.code(), 0, "{}", run.stderr());
    run.stdout()
}

#[test]
fn every_sense_prints_with_its_synonyms_by_count() {
    let project = project();
    let expected = "relation in Synthetic Wordnet 1: 2 senses\n\
        (n) a named set of rows, as a query reads it\n\
        \x20 table: 6 names, new\n\
        \x20 dataset: 0 names, avoided by Relation\n\
        (n) a person connected to another by blood & marriage, or kin's kin\n\
        \x20 kinsman: 0 names, new\n\
        \x20 relative: 0 names, new\n";
    assert_eq!(printed(&project, "relation"), format!("{expected}{CLOSING}"));
    let lonely = "lonely in Synthetic Wordnet 1: 1 sense\n(a) standing alone\n  no synonym\n";
    assert_eq!(printed(&project, "lonely"), format!("{lonely}{CLOSING}"));
}

#[test]
fn a_synonym_is_counted_in_the_names_an_avoid_would_judge() {
    let project = project();
    let output = printed(&project, "relation");
    assert!(output.contains("  table: 6 names, new\n"), "{output}");
    // One name more of each kind that counts, and of each that does not.
    let more = format!("{SOURCE}\npub fn table() {{\n    let tables = 2;\n}}\n");
    project.write("src/lib.rs", &more);
    let output = printed(&project, "relation");
    assert!(output.contains("  table: 7 names, new\n"), "{output}");
}

/// The look-up of `edge` from a folder of the project, by its path from the project's root.
#[track_caller]
fn edge_from(project: &Project, folder: &str) -> String {
    let run = project.shell(&format!("cd '{folder}' && FOUR_LOOPS_WORDNET='{WORDNET}' four-loops wordnet edge"));
    assert_eq!(run.code(), 0, "{}", run.stderr());
    run.stdout()
}

/// A synonym is marked against the stores of the current folder, and counted in the names of
/// the files that they meet (`docs/reference/commands.md`): from the project's root, its root
/// store's, the whole store when it has no domain; from a domain's folder, the domain's too,
/// a sibling domain's files left out.
#[test]
fn a_synonym_is_marked_against_the_stores_of_the_current_folder() {
    let project = project();
    let output = printed(&project, "relation");
    assert!(output.contains("  dataset: 0 names, avoided by Relation\n"), "{output}");
    let edge = "edge in Synthetic Wordnet 1: 1 sense\n(n) a line between two points of a graph\n\
        \x20 arc: 0 names, new\n  link: 0 names, avoided by Edge\n";
    assert_eq!(printed(&project, "edge"), format!("{edge}{CLOSING}"));
    let link = "link in Synthetic Wordnet 1: 1 sense\n(n) a line between two points of a graph\n\
        \x20 arc: 0 names, new\n  edge: 0 names, concept Edge\n";
    assert_eq!(printed(&project, "link"), format!("{link}{CLOSING}"));
    // Edge moves to the engine's store, beside a sibling domain whose code names an arc.
    std::fs::remove_file(project.root().join(".concepts/edge.en-GB.md")).unwrap();
    project.write("src/engine/.concepts/edge.en-GB.md", EDGE);
    let answer = "+++\nconcept = \"Answer\"\ntier = \"kernel\"\n+++\n\n# Answer\n\nWhat a write gives.\n";
    project.write("src/answer/.concepts/answer.en-GB.md", answer);
    project.write("src/answer/lib.rs", "pub struct ArcSet;\n");
    project.ok(&["adopt"]);
    let sense = "edge in Synthetic Wordnet 1: 1 sense\n(n) a line between two points of a graph\n";
    let from = [
        (".", "  arc: 1 name, new\n  link: 0 names, new\n"),
        ("src/engine", "  arc: 0 names, new\n  link: 0 names, avoided by Edge\n"),
        ("src/answer", "  arc: 1 name, new\n  link: 0 names, new\n"),
    ];
    for (folder, synonyms) in from {
        assert_eq!(edge_from(&project, folder), format!("{sense}{synonyms}{CLOSING}"), "from {folder}");
    }
}

#[test]
fn a_phrase_is_looked_up_whole_else_by_its_last_word() {
    let project = project();
    let whole = "base relation in Synthetic Wordnet 1: 1 sense\n(n) a relation that no write fills\n\
        \x20 source table: 1 name, new\n";
    assert_eq!(printed(&project, "base relation"), format!("{whole}{CLOSING}"));
    let output = printed(&project, "derived relation");
    assert!(
        output.starts_with("derived relation, looked up as relation, in Synthetic Wordnet 1: 2 senses\n"),
        "{output}"
    );
    assert!(output.contains("  table: 6 names, new\n"), "{output}");
    // A name's words, as a concept's name or an identifier writes them, look up alike.
    for name in ["BaseRelation", "base_relation", " base relation "] {
        assert!(printed(&project, name).contains("  source table: 1 name, new\n"), "{name}");
    }
    let camel = printed(&project, "DerivedRelation");
    assert!(camel.starts_with("DerivedRelation, looked up as relation, in Synthetic Wordnet 1: 2 senses\n"), "{camel}");
}

#[test]
fn a_word_without_senses_says_so() {
    let project = project();
    assert_eq!(printed(&project, "absent"), format!("absent in Synthetic Wordnet 1: no sense\n{CLOSING}"));
}

#[test]
fn no_wordnet_stops_with_the_variable_named() {
    let project = project();
    let run = project.shell("unset FOUR_LOOPS_WORDNET; four-loops wordnet relation");
    assert_eq!(run.code(), 2, "{}", run.stdout());
    let reason = run.stderr();
    assert!(reason.contains("FOUR_LOOPS_WORDNET") && reason.contains("english-wordnet-2026.xml.gz"), "{reason}");
    assert!(run.stdout().is_empty());
}

#[test]
fn a_file_that_is_not_wn_lmf_stops_with_its_name() {
    let project = project();
    project.write("odd.xml", "<html/>\n");
    let run = project.shell("FOUR_LOOPS_WORDNET=odd.xml four-loops wordnet relation");
    assert_eq!(run.code(), 2, "{}", run.stdout());
    let reason = run.stderr();
    assert!(reason.contains("odd.xml") && reason.contains("is not WN-LMF"), "{reason}");
}

#[test]
fn the_command_changes_no_file_of_the_project() {
    let project = project();
    let before = project.git(&["status", "--porcelain", "--ignored"]);
    printed(&project, "relation");
    assert_eq!(project.git(&["status", "--porcelain", "--ignored"]), before);
}
