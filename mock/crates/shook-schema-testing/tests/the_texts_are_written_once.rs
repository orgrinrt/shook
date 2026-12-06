//! `row` and `manifest` write the text a test of a front takes of a row and of
//! a manifest holding one row on an event.

use shook_schema_testing::{checked, manifest, row};

const GIT: &str = "front = \"git\"\ndoors = [\"hook\"]\n\
    [events.pre-commit]\nblocks = true\ndoors = [\"hook\"]\n";

#[test]
fn a_row_is_the_text_of_one_row_named_a_that_runs_a() {
    assert_eq!(
        row("git", "pre-commit", ""),
        "[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\n"
    );
}

#[test]
fn the_extra_keys_follow_the_row_and_none_follow_the_manifest() {
    assert_eq!(
        row("git", "pre-commit", "budget = 3\n"),
        "[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\nbudget = 3\n"
    );
    assert_eq!(
        manifest("git", "pre-commit", "budget = 3\n"),
        format!(
            "name = \"m\"\n\n{}",
            row("git", "pre-commit", "budget = 3\n")
        )
    );
}

#[test]
fn a_manifest_of_one_row_passes_where_its_declaration_names_the_event() {
    assert_eq!(checked(GIT, &manifest("git", "pre-commit", "")), None);
}

#[test]
fn it_is_refused_at_the_row_where_the_declaration_names_no_such_event() {
    let (key, fault, _) = checked(GIT, &manifest("git", "pre-push", "")).expect("refused");
    assert_eq!(
        (key.as_str(), fault.as_str()),
        ("git.pre-push.0.name", "UnknownEvent")
    );
}

#[test]
fn what_the_extra_holds_is_read_as_a_key_of_the_row() {
    let (key, fault, _) =
        checked(GIT, &manifest("git", "pre-commit", "colour = 1\n")).expect("refused");
    assert_eq!(
        (key.as_str(), fault.as_str()),
        ("git.pre-commit.0.colour", "UnknownKey")
    );
}
