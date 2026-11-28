//! The kept rows are a chain, run by eight rules and no others.

#[path = "common/shook.rs"]
mod shook;
#[path = "common/tree.rs"]
mod tree;

use shook::shook;
use tree::Tree;

const GIT: &str = "front = \"git\"\n\n[events.commit-msg]\n";

/// `shook run` of `commit-msg` over `manifest` with `extra` after the event:
/// (exit, stdout, stderr).
fn run(tree: &Tree, manifest: &str, extra: &[&str]) -> (i32, String, String) {
    tree.write("git.toml", GIT).write("shook.toml", manifest);
    let mut args = vec!["run", "--front", "git.toml", "--manifest", "shook.toml", "commit-msg"];
    args.extend_from_slice(extra);
    shook(tree.dir(), &args, None)
}

#[test]
fn rule_1_a_chain_of_no_row_passes() {
    let tree = Tree::new();
    assert_eq!(
        run(&tree, "name = \"m\"\n", &[]),
        (0, String::new(), String::new())
    );
}

#[test]
fn rule_2_rows_run_one_at_a_time_in_their_order() {
    let tree = Tree::new();
    let manifest = "name = \"m\"\n\n\
        [[git.commit-msg]]\nname = \"c\"\nrun = [\"sh\", \"-c\", \"[ \\\"$(tr '\\\\n' , < log)\\\" = a1,a2,b1,b2, ] && echo c\"]\n\n\
        [[git.commit-msg]]\nname = \"b\"\nrun = [\"sh\", \"-c\", \"[ \\\"$(tr '\\\\n' , < log)\\\" = a1,a2, ] && echo b1 >> log && echo b2 >> log && echo b\"]\n\n\
        [[git.commit-msg]]\nname = \"a\"\nrun = [\"sh\", \"-c\", \"echo a1 >> log; echo a2 >> log; echo a\"]\n";
    let (code, out, _) = run(&tree, manifest, &[]);
    assert_eq!((code, out.as_str()), (0, "a\nb\nc\n"));
}

#[test]
fn rule_3_a_row_runs_in_its_manifests_directory_its_program_found_on_the_path() {
    let tree = Tree::new();
    tree.write("git.toml", GIT).write(
        "sub/shook.toml",
        "name = \"sub\"\n\n[[git.commit-msg]]\nname = \"where\"\nrun = [\"pwd\"]\n",
    );
    let (code, out, _) = shook(
        tree.dir(),
        &["run", "--front", "git.toml", "--manifest", "sub/shook.toml", "commit-msg"],
        None,
    );
    let canonical = std::fs::canonicalize(tree.dir().join("sub")).expect("the directory is there");
    assert_eq!((code, out), (0, format!("{}\n", canonical.display())));
}

#[test]
fn rule_4_the_arguments_after_the_event_are_appended_to_every_row() {
    let tree = Tree::new();
    let manifest = "name = \"m\"\n\n\
        [[git.commit-msg]]\nname = \"a\"\nrun = [\"echo\", \"a\"]\n\n\
        [[git.commit-msg]]\nname = \"b\"\nrun = [\"echo\", \"b\"]\n";
    let (code, out, _) = run(&tree, manifest, &["one", "--two"]);
    assert_eq!((code, out.as_str()), (0, "a one --two\nb one --two\n"));
}

#[test]
fn rule_6_stdout_and_stderr_are_the_rows_own() {
    let tree = Tree::new();
    let manifest = "name = \"m\"\n\n[[git.commit-msg]]\nname = \"a\"\n\
        run = [\"sh\", \"-c\", \"printf 'out\\\\n'; printf 'err\\\\n' >&2\"]\n";
    let (code, out, err) = run(&tree, manifest, &[]);
    assert_eq!((code, out.as_str(), err.as_str()), (0, "out\n", "err\n"));
}

#[test]
fn rule_7_the_first_row_to_exit_non_zero_stops_the_chain_with_its_exit() {
    let tree = Tree::new();
    let manifest = "name = \"m\"\n\n\
        [[git.commit-msg]]\nname = \"a\"\nrun = [\"sh\", \"-c\", \"echo a; exit 3\"]\n\n\
        [[git.commit-msg]]\nname = \"b\"\nrun = [\"sh\", \"-c\", \"echo b; exit 4\"]\n";
    let (code, out, _) = run(&tree, manifest, &[]);
    assert_eq!((code, out.as_str()), (3, "a\n"));
}

#[test]
fn rule_8_a_chain_that_ran_through_exits_0() {
    let tree = Tree::new();
    let manifest = "name = \"m\"\n\n\
        [[git.commit-msg]]\nname = \"a\"\nrun = [\"true\"]\n\n\
        [[git.commit-msg]]\nname = \"b\"\nrun = [\"sh\", \"-c\", \"echo b\"]\n";
    assert_eq!(run(&tree, manifest, &[]), (0, "b\n".into(), String::new()));
}
