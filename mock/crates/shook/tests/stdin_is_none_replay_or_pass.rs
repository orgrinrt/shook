//! Stdin is one of three: `none`, every row reads /dev/null; `replay`, it is
//! read once and every row reads its own copy; `pass`, rows inherit it as it
//! is. The declaration's fixed stdin wins, then a row's own, then the call's.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str =
    "front = \"git\"\n\n[events.commit-msg]\n\n[events.pre-commit]\nstdin = \"none\"\n";

/// Two rows that each print what they read, run with `--stdin <mode>`, fed
/// `in`.
fn two_readers(event: &str, mode: &str, own: &str) -> (i32, String) {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        &format!(
            "name = \"m\"\n\n[[git.{event}]]\nname = \"a\"\nrun = [\"sh\", \"-c\", \"printf 'a:'; cat\"]\n{own}\n\
             [[git.{event}]]\nname = \"b\"\nrun = [\"sh\", \"-c\", \"printf 'b:'; cat\"]\n"
        ),
    );
    let (code, out, _) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "shook.toml", "--stdin", mode, event],
        Some(b"in\n"),
    );
    (code, out)
}

#[test]
fn none_reads_dev_null_in_every_row() {
    assert_eq!(two_readers("commit-msg", "none", ""), (0, "a:b:".into()));
}

#[test]
fn replay_gives_every_row_its_own_copy() {
    assert_eq!(
        two_readers("commit-msg", "replay", ""),
        (0, "a:in\nb:in\n".into())
    );
}

#[test]
fn pass_lets_the_rows_inherit_it_as_it_is() {
    assert_eq!(
        two_readers("commit-msg", "pass", ""),
        (0, "a:in\nb:".into())
    );
}

#[test]
fn a_rows_own_stdin_goes_over_the_calls() {
    assert_eq!(
        two_readers("commit-msg", "none", "stdin = \"replay\"\n"),
        (0, "a:in\nb:".into())
    );
}

#[test]
fn the_declarations_fixed_stdin_goes_over_the_calls() {
    assert_eq!(two_readers("pre-commit", "replay", ""), (0, "a:b:".into()));
}

#[test]
fn a_pass_row_before_a_replay_row_leaves_the_replay_its_copy() {
    // Mutation: a `pass` row inherits stdin as it is even where a later row replays it, so the
    // later row reads nothing.
    assert_eq!(
        two_readers("commit-msg", "replay", "stdin = \"pass\""),
        (0, "a:in\nb:in\n".into())
    );
}
