//! The kept rows of every manifest run in byte order of their full names,
//! `<manifest name>/<row name>`; two of one full name are refused, naming
//! both files. A layer's rows come after the ones below it, and a row is kept
//! where its `when` holds.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.commit-msg]\n";

fn row(name: &str) -> String {
    format!("[[git.commit-msg]]\nname = \"{name}\"\nrun = [\"echo\", \"{name}\"]\n\n")
}

fn run(tree: &Tree, manifests: &[&str]) -> (i32, String, String) {
    tree.write("git.toml", GIT);
    let mut args = vec!["run", "--front", "git.toml"];
    for m in manifests {
        args.extend(["--manifest", m]);
    }
    args.push("commit-msg");
    shook(tree.dir(), &args, None)
}

#[test]
fn rows_of_every_manifest_run_by_full_name_in_byte_order() {
    let tree = Tree::new();
    tree.write(
        "shook.toml",
        &format!("name = \"b\"\n\n{}{}{}", row("z"), row("B"), row("a2")),
    )
    .write("x/shook.toml", &format!("name = \"a\"\n\n{}", row("y")))
    .write("y/shook.toml", &format!("name = \"b-\"\n\n{}", row("a")));
    let (code, out, _) = run(&tree, &["shook.toml", "x/shook.toml", "y/shook.toml"]);
    assert_eq!((code, out.as_str()), (0, "y\na\nB\na2\nz\n"));
}

#[test]
fn two_rows_of_one_full_name_are_refused_naming_both_files() {
    let tree = Tree::new();
    tree.write("x/shook.toml", &format!("name = \"m\"\n\n{}", row("a")))
        .write("shook.toml", &format!("name = \"m\"\n\n{}", row("a")));
    let (code, out, err) = run(&tree, &["x/shook.toml", "shook.toml"]);
    assert_eq!((code, out.as_str()), (64, ""));
    assert_eq!(err, "shook.toml and x/shook.toml both hold the row m/a\n");
}

#[test]
fn a_layers_rows_come_after_the_ones_below_it_and_replace_takes_them_over() {
    let tree = Tree::new();
    tree.write("shook.toml", &format!("name = \"m\"\n\n{}", row("a")))
        .write("shook.local.toml", &row("b"));
    let (code, out, _) = run(&tree, &["shook.toml"]);
    assert_eq!((code, out.as_str()), (0, "a\nb\n"));
    tree.write(
        "shook.local.toml",
        &format!("[meta]\nreplace = [\"git.commit-msg\"]\n\n{}", row("c")),
    );
    let (code, out, _) = run(&tree, &["shook.toml"]);
    assert_eq!((code, out.as_str()), (0, "c\n"));
}

#[test]
fn a_row_is_kept_where_its_when_holds() {
    let tree = Tree::new();
    tree.write(
        "shook.toml",
        &format!(
            "name = \"m\"\n\n[meta.predicates.yes]\nshell = \"true\"\n\n[meta.predicates.no]\nshell = \"false\"\n\n\
             {}\nwhen = \"yes\"\n\n{}\nwhen = \"no\"\n\n{}",
            row("a").trim_end(),
            row("b").trim_end(),
            row("c")
        ),
    );
    let (code, out, err) = run(&tree, &["shook.toml"]);
    assert_eq!((code, out.as_str()), (0, "a\nc\n"), "{err}");
}

#[test]
fn a_when_naming_no_predicate_is_refused_at_its_line() {
    let tree = Tree::new();
    tree.write(
        "shook.toml",
        &format!(
            "name = \"m\"\n\n{}\nwhen = \"maybe\"\n",
            row("a").trim_end()
        ),
    );
    let (code, _, err) = run(&tree, &["shook.toml"]);
    assert_eq!(code, 64);
    assert_eq!(
        err,
        "shook.toml:6: no predicate maybe is defined under meta.predicates\n"
    );
}
