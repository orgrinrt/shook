//! A manifest is read into a room the binary allocates, and read once more at
//! the size a shelf that fell short names: a text past the first room, and
//! more layers than its first slots, both read. The layer shelf names the least
//! a read is known to want, one more than it held, so one read more reads
//! one layer past the first slots.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.commit-msg]\n";

/// `show` of `commit-msg` over `shook.toml` in `tree`: (exit, the blocks
/// shown, stderr).
fn shown(tree: &Tree) -> (i32, usize, String) {
    let (code, out, err) = shook(
        tree.dir(),
        &["show", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"],
        None,
    );
    (
        code,
        out.split("\n\n").filter(|b| !b.is_empty()).count(),
        err,
    )
}

#[test]
fn a_text_past_the_first_room_is_read_once_more() {
    let tree = Tree::new();
    let mut manifest = String::from("name = \"m\"\n\n");
    for i in 0 .. 20 {
        manifest.push_str(&format!(
            "[[git.commit-msg]]\nname = \"row-{i:04}\"\nrun = [\"echo\", \"{}\"]\n\n",
            "x".repeat(4000)
        ));
    }
    assert!(
        manifest.len() > 64 * 1024,
        "the text is past the first room"
    );
    tree.write("git.toml", GIT).write("shook.toml", &manifest);
    assert_eq!(shown(&tree), (0, 20, String::new()));
}

#[test]
fn more_layers_than_the_first_slots_are_read_once_more() {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "shook.toml",
        "name = \"m\"\n\n[[git.commit-msg]]\nname = \"base\"\nrun = [\"true\"]\n",
    );
    for i in 0 .. 16 {
        tree.write(
            &format!("shook.l{i:02}.toml"),
            &format!("[[git.commit-msg]]\nname = \"l{i:02}\"\nrun = [\"true\"]\n"),
        );
    }
    assert_eq!(shown(&tree), (0, 17, String::new()));
}

/// A manifest of one row whose `run` holds `args` arguments.
fn one_long_row(args: usize) -> String {
    let run = vec!["\"a\""; args].join(",");
    format!("name = \"m\"\n\n[[git.commit-msg]]\nname = \"long\"\nrun = [{run}]\n")
}

#[test]
fn more_nodes_than_the_first_room_are_read_once_more() {
    let tree = Tree::new();
    let manifest = one_long_row(6000);
    assert!(manifest.len() < 64 * 1024, "the text fits the first room");
    tree.write("git.toml", GIT).write("shook.toml", &manifest);
    assert_eq!(shown(&tree), (0, 1, String::new()));
}

#[test]
fn a_text_past_the_first_room_gets_the_nodes_it_can_need() {
    let tree = Tree::new();
    let manifest = one_long_row(20000);
    assert!(
        manifest.len() > 64 * 1024,
        "the text is past the first room"
    );
    tree.write("git.toml", GIT).write("shook.toml", &manifest);
    assert_eq!(shown(&tree), (0, 1, String::new()));
}
