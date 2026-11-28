//! `check` refuses each wrong front table with one line, `<file>:<line>:
//! <what>`, and exit 64, and `run` refuses the same before anything runs.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = r#"front = "git"

[events.pre-commit]
paths = true
stdin = "none"

[events.commit-msg]

[row.answers]
kind = "bool"
"#;

/// `manifest` as `shook.toml`, checked against the git declaration: its exit
/// and its stderr.
fn checked(manifest: &str) -> (i32, String) {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write("shook.toml", manifest);
    let (code, _, err) = shook(
        tree.dir(),
        &["check", "--front", "git.toml", "--manifest", "shook.toml"],
        None,
    );
    (code, err)
}

#[test]
fn an_event_the_declaration_does_not_name_is_refused() {
    let (code, err) =
        checked("name = \"m\"\n\n[[git.pre-merge]]\nname = \"x\"\nrun = [\"true\"]\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:4: git.pre-merge.0.name: the front declares no event pre-merge\n"
    );
}

#[test]
fn a_key_that_is_neither_base_nor_declared_is_refused() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\ncolour = \"red\"\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: git.pre-commit.0.colour is neither a base key nor a key the front declares\n"
    );
}

#[test]
fn a_base_key_of_the_wrong_kind_is_refused() {
    let (code, err) = checked("name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = \"true\"\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:5: git.pre-commit.0.run: \"true\" is not list\n"
    );
}

#[test]
fn a_declared_key_of_the_wrong_kind_is_refused() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\nanswers = \"yes\"\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: git.pre-commit.0.answers: \"yes\" is not bool\n"
    );
}

#[test]
fn a_declared_key_of_its_kind_reads() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\nanswers = true\n",
    );
    assert_eq!((code, err.as_str()), (0, ""));
}

#[test]
fn paths_on_an_event_that_touches_none_is_refused() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"x\"\nrun = [\"true\"]\npaths = [\"*.rs\"]\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: git.commit-msg.0.paths: the event commit-msg touches no paths\n"
    );
}

#[test]
fn stdin_on_an_event_the_platform_fixes_is_refused() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\nstdin = \"pass\"\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: git.pre-commit.0.stdin: the platform fixes the stdin of the event pre-commit\n"
    );
}

#[test]
fn stdin_of_no_mode_is_refused() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"x\"\nrun = [\"true\"]\nstdin = \"all\"\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: git.commit-msg.0.stdin: \"all\" is not one of none, replay, pass\n"
    );
}

#[test]
fn two_rows_of_one_name_in_the_manifest_are_refused_at_the_second() {
    let (code, err) = checked(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\n\n[[git.commit-msg]]\nname = \"x\"\nrun = [\"true\"]\n",
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:8: git.commit-msg.0.name: another row of the manifest is named x\n"
    );
}

#[test]
fn a_row_with_no_name_is_refused() {
    let (code, err) = checked("name = \"m\"\n\n[[git.pre-commit]]\nrun = [\"true\"]\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:3: git.pre-commit.0 has no name; every row has one\n"
    );
}

#[test]
fn a_row_with_no_run_is_refused() {
    let (code, err) = checked("name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:3: git.pre-commit.0 has no run; every row has one\n"
    );
}

#[test]
fn an_empty_run_is_refused() {
    let (code, err) = checked("name = \"m\"\n\n[[git.pre-commit]]\nname = \"x\"\nrun = []\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:5: git.pre-commit.0.run is empty; a row runs a program\n"
    );
}

#[test]
fn an_event_that_holds_no_rows_is_refused() {
    let (code, err) = checked("name = \"m\"\n\n[git]\npre-commit = 1\n");
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:4: git.pre-commit holds no array of tables, which rows are\n"
    );
}

#[test]
fn a_manifest_with_no_name_is_refused() {
    let (code, err) = checked("[[git.pre-commit]]\nname = \"x\"\nrun = [\"true\"]\n");
    assert_eq!(code, 64);
    assert_eq!(err, "shook.toml: the manifest names no name\n");
}

#[test]
fn run_refuses_a_wrong_table_before_any_row_runs() {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"a\"\nrun = [\"touch\", \"ran\"]\n\n[[git.commit-msg]]\nname = \"b\"\nrun = [\"true\"]\ncolour = 1\n",
    );
    let (code, _, err) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"],
        None,
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:10: git.commit-msg.1.colour is neither a base key nor a key the front declares\n"
    );
    assert!(!tree.dir().join("ran").exists(), "no row ran");
}
