//! `shook check` reads every manifest against every declaration handed in and
//! prints one line for each front table none of them covers, exiting 0 where
//! everything reads and 64 where something does not.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.pre-commit]\n";
const CLAUDE: &str = "front = \"claude\"\n\n[events.PreToolUse]\n";

fn check(tree: &Tree, fronts: &[&str]) -> (i32, String, String) {
    tree.write("git.toml", GIT).write("claude.toml", CLAUDE);
    let mut args = vec!["check"];
    for f in fronts {
        args.extend(["--front", f]);
    }
    args.extend(["--manifest", "shook.toml"]);
    shook(tree.dir(), &args, None)
}

const MANIFEST: &str = "name = \"m\"\n\n[shook]\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"true\"]\n\n\
    [[gti.pre-commit]]\nname = \"b\"\nrun = [\"true\"]\n\n\
    [[claude.PreToolUse]]\nname = \"c\"\nrun = [\"true\"]\n";

#[test]
fn a_table_no_declaration_covers_is_named_once() {
    let tree = Tree::new();
    tree.write("shook.toml", MANIFEST);
    let (code, out, err) = check(&tree, &["git.toml", "claude.toml"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        "shook.toml:9: gti is a table no front declaration handed in covers\n"
    );
}

#[test]
fn every_front_left_out_is_named() {
    let tree = Tree::new();
    tree.write("shook.toml", MANIFEST);
    let (code, out, _) = check(&tree, &["git.toml"]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "shook.toml:9: gti is a table no front declaration handed in covers\n\
         shook.toml:13: claude is a table no front declaration handed in covers\n"
    );
}

#[test]
fn a_table_that_does_not_read_is_64_and_the_rest_are_still_named() {
    let tree = Tree::new();
    tree.write(
        "shook.toml",
        &MANIFEST.replace("[[git.pre-commit]]", "[[git.pre-push]]"),
    );
    let (code, out, err) = check(&tree, &["git.toml", "claude.toml"]);
    assert_eq!(code, 64);
    assert_eq!(
        out,
        "shook.toml:9: gti is a table no front declaration handed in covers\n"
    );
    assert_eq!(
        err,
        "shook.toml:6: git.pre-push.0.name: the front declares no event pre-push\n"
    );
}
