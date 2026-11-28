//! `shook show` prints the kept rows of the event, one block each: the full
//! name, the directory, each argument on a line of its own, then the front's
//! declared keys after a line `--` as `key=value`, then an empty line.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.commit-msg]\n\n[row.answers]\nkind = \"bool\"\n\n[row.label]\nkind = \"text\"\n";

#[test]
fn every_kept_row_is_one_block_in_the_order_rows_run() {
    let tree = Tree::new();
    tree.write("git.toml", GIT)
        .write(
            "shook.toml",
            "name = \"m\"\n\n[meta.predicates.no]\nshell = \"false\"\n\n\
             [[git.commit-msg]]\nname = \"b\"\nrun = [\"echo\", \"two words\", \"{paths}\"]\nlabel = \"x\"\nanswers = true\n\n\
             [[git.commit-msg]]\nname = \"a\"\nrun = [\"true\"]\n\n\
             [[git.commit-msg]]\nname = \"c\"\nrun = [\"false\"]\nwhen = \"no\"\n",
        )
        .write("sub/shook.toml", "name = \"s\"\n\n[[git.commit-msg]]\nname = \"a\"\nrun = [\"ls\"]\n");
    let (code, out, err) = shook(
        tree.dir(),
        &[
            "show",
            "--front",
            "git.toml",
            "--manifest",
            "sub/shook.toml",
            "--manifest",
            "shook.toml",
            "commit-msg",
        ],
        None,
    );
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        "name m/a\ndir .\narg true\n\nname m/b\ndir .\narg echo\narg two words\narg {paths}\nkey answers=true\nkey label=x\n\nname s/a\ndir sub\narg ls\n\n"
    );
}

#[test]
fn an_event_with_no_kept_row_prints_nothing() {
    let tree = Tree::new();
    tree.write("git.toml", GIT)
        .write("shook.toml", "name = \"m\"\n");
    let (code, out, _) = shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"],
        None,
    );
    assert_eq!((code, out.as_str()), (0, ""));
}

#[test]
fn an_empty_argument_and_one_that_is_two_dashes_keep_their_roles() {
    // Mutation: an argument is printed bare, so an empty one ends its block and `--` reads as a frame.
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"a\"\nrun = [\"printf\", \"\", \"--\"]\n",
    );
    let (code, out, _) = shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"],
        None,
    );
    assert_eq!(
        (code, out.as_str()),
        (0, "name m/a\ndir .\narg printf\narg \narg --\n\n")
    );
}
