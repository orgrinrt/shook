//! `check` walks a front's table against its declaration and answers the
//! first refusal, with the layer, the event, the row's place and the key.

#[path = "common/git.rs"]
mod git;

use git::GIT;
use notko::{Maybe, Outcome};
use shook_schema::check;
use shook_schema_testing::{declared, stack};

/// What `check` answers for the manifest `files` against the front `GIT`
/// declares: `None` where it passes, else the refusal's file, event, place,
/// key and fault, the fault as its words.
fn checked(files: &[(&str, &str)]) -> Option<(String, String, Maybe<usize>, String, String)> {
    declared(GIT, |d| {
        stack(files, |s| {
            match check(d, s) {
                Outcome::Ok(()) => None,
                Outcome::Err(bad) => {
                    Some((
                        bad.layer().label().to_owned(),
                        bad.event().to_owned(),
                        bad.place(),
                        bad.key().to_owned(),
                        format!("{:?}", bad.fault()),
                    ))
                },
            }
        })
    })
}

fn base(rows: &str) -> String {
    format!("name = \"m\"\n\n{rows}")
}

const ROW: &str = "[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\n";

#[test]
fn a_table_of_the_declared_shape_passes() {
    let text = base(&format!(
        "{ROW}when = \"ci\"\npaths = [\"*.rs\"]\nstdin = \"replay\"\nanswers = true\ncolour = \"red\"\n\
         [[git.pre-push]]\nname = \"test\"\nrun = [\"cargo\", \"test\"]\n"
    ));
    assert_eq!(checked(&[("shook.toml", &text)]), None);
}

#[test]
fn another_front_s_table_is_none_of_this_check_s() {
    let text = base(&format!(
        "{ROW}[[claude.Stop]]\nwhatever = 1\n[shook]\nx = 1\n"
    ));
    assert_eq!(checked(&[("shook.toml", &text)]), None);
}

fn fault(text: &str) -> (String, Maybe<usize>, String, String) {
    let (_, event, place, key, fault) = checked(&[("shook.toml", &base(text))]).expect("refused");
    (event, place, key, fault)
}

#[test]
fn an_event_the_declaration_does_not_name_is_refused() {
    let got = fault(&shook_schema_testing::row("git", "pre-rebase", ""));
    assert_eq!(
        got,
        (
            "pre-rebase".into(),
            Maybe::Isnt,
            "git.pre-rebase.0.name".into(),
            "UnknownEvent".into()
        )
    );
}

#[test]
fn a_front_or_an_event_holding_no_rows_is_refused() {
    let got = checked(&[("shook.toml", "name = \"m\"\ngit = 1\n")]).expect("refused");
    assert_eq!((got.3.as_str(), got.4.as_str()), ("git", "NotRows"));
    let got = fault("[git.pre-commit]\nname = \"a\"\n");
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-commit", "NotRows")
    );
}

#[test]
fn a_key_neither_base_nor_declared_is_refused() {
    let got = fault(&format!("{ROW}matcher = \"Bash\"\n"));
    assert_eq!(
        got,
        (
            "pre-commit".into(),
            Maybe::Is(0),
            "git.pre-commit.0.matcher".into(),
            "UnknownKey".into()
        )
    );
    let got = fault(&format!("{ROW}[git.pre-commit.extra]\nx = 1\n"));
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-commit.0.extra.x", "UnknownKey")
    );
    let got = fault(&format!("{ROW}[git.pre-commit.when]\nx = 1\n"));
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-commit.0.when.x", "UnknownKey")
    );
}

#[test]
fn a_base_key_of_the_wrong_kind_is_refused() {
    for (extra, key) in [
        ("when = 1\n", "git.pre-commit.0.when"),
        ("when = \"a.b\"\n", "git.pre-commit.0.when"),
        ("paths = \"*.rs\"\n", "git.pre-commit.0.paths"),
        ("paths = [1]\n", "git.pre-commit.0.paths"),
        ("stdin = \"all\"\n", "git.pre-commit.0.stdin"),
    ] {
        let got = fault(&format!("{ROW}{extra}"));
        assert_eq!(got.2, key, "{extra}");
        assert!(got.3.starts_with("WrongKind"), "{extra}: {}", got.3);
    }
    let got = fault("[[git.pre-commit]]\nname = 1\nrun = [\"a\"]\n");
    assert_eq!(got.2, "git.pre-commit.0.name");
    let got = fault("[[git.pre-commit]]\nname = \"a\"\nrun = \"a\"\n");
    assert_eq!(got.2, "git.pre-commit.0.run");
    let got = fault("[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\", 1]\n");
    assert_eq!(got.2, "git.pre-commit.0.run");
}

#[test]
fn a_declared_key_is_checked_by_the_kind_it_declares() {
    assert!(
        fault(&format!("{ROW}answers = \"yes\"\n"))
            .3
            .starts_with("WrongKind")
    );
    assert!(
        fault(&format!("{ROW}colour = 1\n"))
            .3
            .starts_with("WrongKind")
    );
}

#[test]
fn every_kind_renki_config_names_is_checked_as_a_row_key() {
    for (kind, good, bad) in [
        ("bool", "true", "1"),
        ("int", "3", "\"3\""),
        ("text", "\"a\"", "true"),
        ("path", "\"a/b\"", "\"\""),
        ("list", "[\"a\", \"b\"]", "\"a\""),
        ("predicate", "\"ci\"", "\"a.b\""),
    ] {
        let declaration = format!("{GIT}[row.extra]\nkind = \"{kind}\"\n");
        let answer = |value: &str| {
            let text = base(&format!("{ROW}extra = {value}\n"));
            declared(&declaration, |d| {
                stack(&[("shook.toml", &text)], |s| {
                    match check(d, s) {
                        Outcome::Ok(()) => None,
                        Outcome::Err(bad) => Some(format!("{:?}", bad.fault())),
                    }
                })
            })
        };
        assert_eq!(answer(good), None, "{kind} takes {good}");
        let refused = answer(bad).unwrap_or_default();
        assert!(
            refused.starts_with("WrongKind"),
            "{kind} refuses {bad}: {refused}"
        );
    }
}

#[test]
fn paths_on_an_event_that_touches_none_is_refused() {
    let got = fault(&shook_schema_testing::row(
        "git",
        "pre-push",
        "paths = [\"*\"]\n",
    ));
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-push.0.paths", "PathsUntouched")
    );
}

#[test]
fn stdin_on_an_event_whose_stdin_the_platform_fixes_is_refused() {
    let got = fault(&shook_schema_testing::row(
        "git",
        "pre-push",
        "stdin = \"none\"\n",
    ));
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-push.0.stdin", "StdinFixed")
    );
}

#[test]
fn a_run_with_no_program_is_refused() {
    for run in ["[]", "[\"\"]", "[\"\", \"x\"]"] {
        let got = fault(&format!("[[git.pre-commit]]\nname = \"a\"\nrun = {run}\n"));
        assert_eq!(
            (got.2.as_str(), got.3.as_str()),
            ("git.pre-commit.0.run", "EmptyRun"),
            "{run}"
        );
    }
}

#[test]
fn a_row_with_no_name_or_no_run_is_refused_at_the_row() {
    let got = fault("[[git.pre-commit]]\nrun = [\"a\"]\n");
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-commit.0", "Missing(\"name\")")
    );
    let got = fault("[[git.pre-commit]]\nname = \"a\"\n");
    assert_eq!(
        (got.2.as_str(), got.3.as_str()),
        ("git.pre-commit.0", "Missing(\"run\")")
    );
}

#[test]
fn a_row_holding_no_key_is_refused() {
    let got = fault(&format!("{ROW}[[git.pre-commit]]\n"));
    assert_eq!(got.1, Maybe::Is(1));
    assert_eq!(got.3, "Missing(\"name\")");
}

#[test]
fn a_name_outside_the_grammar_is_refused() {
    for name in ["", "a/b"] {
        let got = fault(&format!(
            "[[git.pre-commit]]\nname = \"{name}\"\nrun = [\"a\"]\n"
        ));
        assert_eq!(
            (got.2.as_str(), got.3.as_str()),
            ("git.pre-commit.0.name", "BadName"),
            "{name}"
        );
    }
}

#[test]
fn a_newline_is_no_refusal() {
    let text = "[[git.pre-commit]]\nname = \"a\\nb\"\nrun = [\"echo\", \"one\\ntwo\"]\npaths = [\"a\\nb\"]\n";
    assert_eq!(checked(&[("shook.toml", &base(text))]), None);
}

#[test]
fn a_refusal_names_the_layer_it_stands_in() {
    let local = "[[git.pre-commit]]\nname = \"b\"\nrun = [\"b\"]\ncolour = 1\n";
    let got = checked(&[("shook.toml", &base(ROW)), ("shook.local.toml", local)]).expect("refused");
    assert_eq!(got.0, "shook.local.toml");
    assert_eq!(
        (got.2, got.3.as_str()),
        (Maybe::Is(0), "git.pre-commit.0.colour")
    );
}

#[test]
fn two_rows_of_one_name_are_refused_at_the_second() {
    let local = "[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"b\"]\n";
    let got = checked(&[("shook.toml", &base(ROW)), ("shook.local.toml", local)]).expect("refused");
    assert_eq!(got.0, "shook.local.toml");
    assert_eq!(
        (got.2, got.3.as_str(), got.4.as_str()),
        (Maybe::Is(0), "git.pre-commit.0.name", "NamedTwice(\"fmt\")")
    );
}

#[test]
fn two_rows_of_one_name_on_two_events_are_refused_too() {
    let text = base(&format!(
        "{ROW}[[git.post-commit]]\nname = \"fmt\"\nrun = [\"b\"]\n"
    ));
    let got = checked(&[("shook.toml", &text)]).expect("refused");
    assert_eq!(
        (got.1.as_str(), got.4.as_str()),
        ("post-commit", "NamedTwice(\"fmt\")")
    );
}

#[test]
fn rows_a_replace_takes_over_are_not_counted_twice() {
    let local =
        "meta.replace = [\"git.pre-commit\"]\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"b\"]\n";
    assert_eq!(
        checked(&[("shook.toml", &base(ROW)), ("shook.local.toml", local)]),
        None
    );
}

#[test]
fn a_row_of_another_front_holding_the_name_is_refused_at_the_second() {
    // another front first: the front's own row is the second
    let text = base(&format!(
        "[[claude.Stop]]\nname = \"fmt\"\nrun = [\"b\"]\n{ROW}"
    ));
    let got = checked(&[("shook.toml", &text)]).expect("refused");
    assert_eq!(
        (got.1.as_str(), got.3.as_str(), got.4.as_str()),
        ("pre-commit", "git.pre-commit.0.name", "NamedTwice(\"fmt\")")
    );
    // the front first: the other front's row is the second
    let text = base(&format!(
        "{ROW}[[claude.Stop]]\nname = \"fmt\"\nrun = [\"b\"]\n"
    ));
    let got = checked(&[("shook.toml", &text)]).expect("refused");
    assert_eq!(
        (got.1.as_str(), got.3.as_str(), got.4.as_str()),
        ("Stop", "claude.Stop.0.name", "NamedTwice(\"fmt\")")
    );
}

#[test]
fn a_pair_of_one_name_in_two_other_fronts_is_theirs_to_refuse() {
    let text = base(&format!(
        "{ROW}[[claude.Stop]]\nname = \"x\"\nrun = [\"b\"]\n[[nut.run]]\nname = \"x\"\nrun = [\"c\"]\n"
    ));
    assert_eq!(checked(&[("shook.toml", &text)]), None);
}

#[test]
fn a_row_of_another_front_whose_name_does_not_read_is_passed_over() {
    let text = base(&format!(
        "{ROW}[[claude.Stop]]\nname = 1\nrun = [\"b\"]\n[[claude.Stop]]\nrun = [\"c\"]\n"
    ));
    assert_eq!(checked(&[("shook.toml", &text)]), None);
}
