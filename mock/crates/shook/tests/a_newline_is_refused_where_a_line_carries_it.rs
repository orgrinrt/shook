//! An argument of `run`, a glob of `paths` and a name holding a newline are
//! refused when read, naming the row and the key: an entry the base runs
//! holds one argument a line.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.pre-commit]\npaths = true\n";

fn shown(manifest: &str) -> (i32, String, String) {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write("shook.toml", manifest);
    shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "pre-commit"],
        None,
    )
}

#[test]
fn an_argument_holding_a_newline_is_refused() {
    let got = shown(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"echo\", \"one\\ntwo\"]\n",
    );
    assert_eq!(
        got,
        (
            64,
            String::new(),
            "shook.toml:5: git.pre-commit.0.run holds a newline, which no line can carry\n".into()
        )
    );
}

#[test]
fn a_glob_holding_a_newline_is_refused() {
    let got = shown(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"true\"]\npaths = [\"*.rs\\n\"]\n",
    );
    assert_eq!(
        got,
        (
            64,
            String::new(),
            "shook.toml:6: git.pre-commit.0.paths holds a newline, which no line can carry\n"
                .into()
        )
    );
}

#[test]
fn a_row_name_holding_a_newline_is_refused() {
    let got = shown("name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\\nb\"\nrun = [\"true\"]\n");
    assert_eq!(
        got,
        (
            64,
            String::new(),
            "shook.toml:4: git.pre-commit.0.name holds a newline, which no line can carry\n".into()
        )
    );
}

#[test]
fn a_manifest_name_holding_a_newline_is_refused() {
    let got = shown("name = \"m\\nn\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"true\"]\n");
    assert_eq!(
        got,
        (
            64,
            String::new(),
            "shook.toml:1: name holds a newline, which no line can carry\n".into()
        )
    );
}

#[test]
fn text_with_no_newline_reads() {
    let got = shown(
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a b\"\nrun = [\"echo\", \"one\\ttwo\"]\n",
    );
    assert_eq!(
        got,
        (
            0,
            "name m/a b\ndir .\narg echo\narg one\ttwo\n\n".into(),
            String::new()
        )
    );
}

#[test]
fn a_declared_value_holding_a_newline_is_refused() {
    // Mutation: the declared keys are shown as they are, so a value's newline splits its line.
    let tree = Tree::new();
    tree.write("git.toml", "front = \"git\"\n\n[events.pre-commit]\n\n[row.note]\nkind = \"text\"\n")
        .write("shook.toml", "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"true\"]\nnote = \"one\\ntwo\"\n");
    let (code, out, err) = shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "pre-commit"],
        None,
    );
    assert_eq!((code, out.as_str()), (64, ""));
    assert!(err.contains("note holds a newline"), "{err}");
    tree.write(
        "shook.toml",
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"true\"]\nnote = \"one two\"\n",
    );
    let (code, out, _) = shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "pre-commit"],
        None,
    );
    assert_eq!(
        (code, out.as_str()),
        (0, "name m/a\ndir .\narg true\nkey note=one two\n\n"),
        "control"
    );
}
