//! A front's declaration is checked whole when read: an unknown key, an event
//! or a row key named twice, a kind renki-config has not and a row key
//! shadowing a base key are refused with exit 64, and nothing runs.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const MANIFEST: &str =
    "name = \"m\"\n\n[[git.commit-msg]]\nname = \"x\"\nrun = [\"touch\", \"ran\"]\n";

/// `declaration` as `git.toml`, with a manifest of one row: the exit and the
/// stderr of `run`, and whether the row ran.
fn read(declaration: &str) -> (i32, String, bool) {
    let tree = Tree::new();
    tree.write("git.toml", declaration)
        .write("shook.toml", MANIFEST);
    let (code, _, err) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"],
        None,
    );
    (code, err, tree.dir().join("ran").exists())
}

#[test]
fn a_declaration_that_reads_runs_its_event() {
    assert_eq!(
        read("front = \"git\"\n\n[events.commit-msg]\n"),
        (0, String::new(), true)
    );
}

#[test]
fn an_unknown_key_is_refused() {
    let got = read("front = \"git\"\nversion = 1\n\n[events.commit-msg]\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:2: version is no key of a front's declaration\n".into(),
            false
        )
    );
}

#[test]
fn an_unknown_key_of_an_event_is_refused() {
    let got = read("front = \"git\"\n\n[events.commit-msg]\nfails = true\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:4: events.commit-msg.fails is no key of a front's declaration\n".into(),
            false
        )
    );
}

#[test]
fn an_event_named_twice_is_refused() {
    let (code, err, ran) = read("front = \"git\"\n\n[events.commit-msg]\n\n[events.commit-msg]\n");
    assert_eq!((code, ran), (64, false));
    assert!(err.starts_with("git.toml:5: "), "{err}");
}

#[test]
fn a_row_key_named_twice_is_refused() {
    let (code, err, ran) = read(
        "front = \"git\"\n\n[events.commit-msg]\n\n[row.answers]\nkind = \"bool\"\n\n[row.answers]\nkind = \"int\"\n",
    );
    assert_eq!((code, ran), (64, false));
    assert!(err.starts_with("git.toml:8: "), "{err}");
}

#[test]
fn a_kind_renki_config_has_not_is_refused() {
    let got = read("front = \"git\"\n\n[events.commit-msg]\n\n[row.answers]\nkind = \"float\"\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:6: row.answers.kind: renki-config has no kind float\n".into(),
            false
        )
    );
}

#[test]
fn a_row_key_shadowing_a_base_key_is_refused() {
    let got = read("front = \"git\"\n\n[events.commit-msg]\n\n[row.run]\nkind = \"text\"\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:6: row.run.kind is a base key every row has already\n".into(),
            false
        )
    );
}

#[test]
fn an_absent_of_no_word_is_refused() {
    let got = read("front = \"git\"\n\n[events.commit-msg]\nabsent = \"block\"\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:4: events.commit-msg.absent: \"block\" is not one of pass, refuse\n".into(),
            false
        )
    );
}

#[test]
fn a_declaration_naming_no_front_is_refused() {
    let got = read("[events.commit-msg]\n");
    assert_eq!(
        got,
        (
            64,
            "git.toml:1: the declaration names no front\n".into(),
            false
        )
    );
}
