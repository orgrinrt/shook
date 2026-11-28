//! `{paths}`, an argument that is exactly that, becomes the touched paths
//! under the row's manifest directory, relative to it, one argument each; at
//! an event touching nothing it is no argument at all. A touched path holding
//! a newline stops the event before anything runs, and a row naming `paths`
//! is refused until a glob can be matched.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.pre-commit]\npaths = true\n";

const ROW: &str = "[[git.pre-commit]]\nname = \"list\"\nrun = [\"sh\", \"-c\", \"for p; do echo \\\"[$p]\\\"; done\", \"-\", \"{paths}\", \"{paths}x\"]\n";

/// A root manifest and one in `sub`, each with the row printing its
/// arguments, run with `paths` as the touched paths, NUL separated.
fn listed(paths: Option<&[u8]>) -> (i32, String, String, bool) {
    let tree = Tree::new();
    tree.write("git.toml", GIT)
        .write("shook.toml", &format!("name = \"root\"\n\n{ROW}"))
        .write("sub/shook.toml", &format!("name = \"sub\"\n\n{ROW}"));
    let mut args = vec!["run", "--front", "git.toml", "--manifest", "shook.toml"];
    args.extend(["--manifest", "sub/shook.toml"]);
    if let Some(paths) = paths {
        std::fs::write(tree.dir().join("touched"), paths).expect("written");
        args.extend(["--paths", "touched"]);
    }
    args.push("pre-commit");
    let (code, out, err) = shook(tree.dir(), &args, None);
    (code, out, err, tree.dir().join("touched").exists())
}

#[test]
fn every_touched_path_under_the_manifests_directory_is_one_argument() {
    let (code, out, ..) = listed(Some(b"a.rs\0sub/b c.rs\0subway/d.rs\0sub/e/f.rs\0"));
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "[a.rs]\n[sub/b c.rs]\n[subway/d.rs]\n[sub/e/f.rs]\n[{paths}x]\n[b c.rs]\n[e/f.rs]\n[{paths}x]\n"
    );
}

#[test]
fn at_an_event_touching_nothing_it_is_no_argument() {
    let (code, out, ..) = listed(None);
    assert_eq!((code, out.as_str()), (0, "[{paths}x]\n[{paths}x]\n"));
    let (code, out, ..) = listed(Some(b""));
    assert_eq!((code, out.as_str()), (0, "[{paths}x]\n[{paths}x]\n"));
}

#[test]
fn a_touched_path_holding_a_newline_stops_the_event_naming_it() {
    let (code, out, err, _) = listed(Some(b"a.rs\0b\nc.rs\0"));
    assert_eq!((code, out.as_str()), (64, ""));
    assert_eq!(
        err,
        "touched: the touched path \"b\\nc.rs\" holds a newline, which no line can carry\n"
    );
}

#[test]
fn a_row_naming_paths_is_refused_until_a_glob_can_be_matched() {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"touch\", \"ran\"]\npaths = [\"*.rs\"]\n",
    );
    let (code, _, err) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "shook.toml", "pre-commit"],
        None,
    );
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: paths cannot select rows yet: the glob crate that matches them does not exist\n"
    );
    assert!(!tree.dir().join("ran").exists());
}
