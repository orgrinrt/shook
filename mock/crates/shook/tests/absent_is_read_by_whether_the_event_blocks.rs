//! `shook absent` answers what an event does where its front cannot run: the
//! declared `absent`, else `refuse` where the event blocks and `pass` where it
//! does not.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.pre-commit]\nblocks = true\n\n\
                   [events.post-commit]\n\n[events.commit-msg]\nblocks = true\nabsent = \"pass\"\n";

fn absent(event: &str) -> (i32, String, String) {
    let tree = Tree::new();
    tree.write("git.toml", GIT);
    shook(tree.dir(), &["absent", "--front", "git.toml", event], None)
}

#[test]
fn an_event_that_blocks_refuses_and_one_that_does_not_passes() {
    // Mutation: `refuse` is the default for every event, whether or not it blocks.
    assert_eq!(absent("pre-commit"), (0, "refuse\n".into(), String::new()));
    assert_eq!(absent("post-commit"), (0, "pass\n".into(), String::new()));
}

#[test]
fn a_declared_absent_goes_over_the_default() {
    // Mutation: `absent` is derived from `blocks` alone and the declared value is dropped.
    assert_eq!(absent("commit-msg"), (0, "pass\n".into(), String::new()));
}

#[test]
fn an_event_the_front_does_not_declare_is_refused() {
    let (code, out, err) = absent("pre-push");
    assert_eq!((code, out.as_str()), (64, ""));
    assert!(err.contains("declares no event pre-push"), "{err}");
}
