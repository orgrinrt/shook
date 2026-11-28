//! A row that cannot start is an exit of 127, said on stderr; a mistake in
//! the call, or a manifest or a declaration that does not read, is 64.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.commit-msg]\n";

fn run(tree: &Tree, args: &[&str]) -> (i32, String, String) {
    shook(tree.dir(), args, None)
}

const RUN: [&str; 6] = ["run", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"];

#[test]
fn a_program_that_cannot_be_started_is_127_and_stops_the_chain() {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"a\"\nrun = [\"no-such-program-anywhere\"]\n\n\
         [[git.commit-msg]]\nname = \"b\"\nrun = [\"touch\", \"ran\"]\n",
    );
    let (code, _, err) = run(&tree, &RUN);
    assert_eq!(code, 127);
    assert!(
        err.starts_with("shook: m/a: no-such-program-anywhere cannot be started in "),
        "{err}"
    );
    assert!(!tree.dir().join("ran").exists());
}

#[test]
fn a_directory_that_cannot_be_entered_is_127() {
    let tree = Tree::new();
    // the row's `when` moves its own directory away once the manifest is read
    tree.write("git.toml", GIT).write(
        "sub/shook.toml",
        "name = \"m\"\n\n[meta.predicates.moved]\nshell = \"mv ../sub ../gone\"\n\n\
         [[git.commit-msg]]\nname = \"a\"\nrun = [\"touch\", \"ran\"]\nwhen = \"moved\"\n",
    );
    let (code, _, err) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "sub/shook.toml", "commit-msg"],
        None,
    );
    assert_eq!(
        (code, err.as_str()),
        (127, "shook: m/a: sub cannot be entered\n")
    );
    assert!(tree.dir().join("gone").is_dir() && !tree.dir().join("gone/ran").exists());
}

#[test]
fn a_mistake_in_the_call_is_64() {
    let tree = Tree::new();
    tree.write("git.toml", GIT)
        .write("shook.toml", "name = \"m\"\n");
    for args in [
        &[][..],
        &["frobnicate"][..],
        &["run", "--manifest", "shook.toml", "commit-msg"][..],
        &["run", "--front", "git.toml", "commit-msg"][..],
        &["run", "--front", "git.toml", "--manifest", "shook.toml"][..],
        &[
            "run",
            "--front",
            "git.toml",
            "--manifest",
            "shook.toml",
            "--stdin",
            "all",
            "commit-msg",
        ][..],
        &["run", "--front", "git.toml", "--manifest", "shook.toml", "pre-merge"][..],
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg", "extra"][..],
        &["version", "extra"][..],
    ] {
        let (code, out, err) = run(&tree, args);
        assert_eq!((code, out.as_str()), (64, ""), "{args:?}: {err}");
        assert_eq!(err.lines().count(), 1, "{args:?}: one line: {err}");
    }
}

#[test]
fn a_manifest_that_does_not_read_is_64_and_names_its_line() {
    let tree = Tree::new();
    tree.write("git.toml", GIT)
        .write("shook.toml", "name = \"m\"\nname = \"n\"\n");
    let (code, _, err) = run(&tree, &RUN);
    assert_eq!(code, 64);
    assert!(err.starts_with("shook.toml:2: "), "{err}");
}

#[test]
fn version_names_the_binary_and_exits_0() {
    let tree = Tree::new();
    let (code, out, _) = run(&tree, &["version"]);
    assert_eq!((code, out.starts_with("shook ")), (0, true), "{out}");
}
