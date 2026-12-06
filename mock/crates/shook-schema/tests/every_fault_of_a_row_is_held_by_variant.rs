//! Every variant of `Fault` has fixtures that are refused with it, at the key
//! each stands at and with its words, written one row a variant: a variant no
//! row names stops the build. The places a variant stands at that were tested
//! at one event or one value are refused at each.

#[path = "common/claude.rs"]
mod claude;
#[path = "common/git.rs"]
mod git;
#[macro_use]
#[path = "common/held.rs"]
mod held;

use claude::CLAUDE;
use git::GIT;
use notko::Outcome;
use shook_schema::{Fault, check, manifest_name};
use shook_schema_testing::{checked, declared, manifest, manifest_of, row, stack};

/// What a fixture is refused by: `check` against a declaration, or the
/// manifest's own name.
enum By {
    Check(&'static str),
    Name,
}

/// A fixture: what refuses it, the manifest, the key and the words.
type Case = (By, String, &'static str, &'static str);

/// The row of the variant, the key and the words the manifest `text` is
/// refused with by `by`; none where it passes.
fn refused(by: &By, text: &str) -> Option<(&'static str, String, String)> {
    stack(&[("shook.toml", text)], |s| {
        match by {
            By::Check(declaration) => {
                declared(declaration, |d| {
                    match check(d, s) {
                        Outcome::Ok(()) => None,
                        Outcome::Err(bad) => {
                            Some((row_of(&bad.fault()), bad.key().to_owned(), bad.to_string()))
                        },
                    }
                })
            },
            By::Name => {
                match manifest_name(s) {
                    Outcome::Ok(_) => None,
                    Outcome::Err(bad) => {
                        Some((row_of(&bad.fault()), bad.key().to_owned(), bad.to_string()))
                    },
                }
            },
        }
    })
}

const ROW: &str = "[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\n";

held! {
    Case, Fault<'_>,
    Fault::UnknownEvent => [
        (
            By::Check(GIT),
            manifest("git", "pre-rebase", ""),
            "git.pre-rebase.0.name",
            "git.pre-rebase.0.name: the front declares no event pre-rebase",
        ),
    ],
    Fault::UnknownKey => [
        (
            By::Check(GIT),
            manifest_of(&format!("{ROW}matcher = \"x\"\n")),
            "git.pre-commit.0.matcher",
            "git.pre-commit.0.matcher is neither a base key nor a key the front declares",
        ),
    ],
    Fault::NotRows => [
        (
            By::Check(GIT),
            "name = \"m\"\ngit = 1\n".into(),
            "git",
            "git holds no array of tables, which rows are",
        ),
    ],
    Fault::WrongKind(_) => [
        (
            By::Check(GIT),
            manifest_of(&format!("{ROW}answers = \"yes\"\n")),
            "git.pre-commit.0.answers",
            "git.pre-commit.0.answers: \"yes\" is not bool",
        ),
    ],
    Fault::PathsUntouched => [
        (
            By::Check(GIT),
            manifest("git", "pre-push", "paths = [\"*\"]\n"),
            "git.pre-push.0.paths",
            "git.pre-push.0.paths: the event pre-push touches no paths",
        ),
    ],
    Fault::StdinFixed => [
        (
            By::Check(GIT),
            manifest("git", "pre-push", "stdin = \"none\"\n"),
            "git.pre-push.0.stdin",
            "git.pre-push.0.stdin: the platform fixes the stdin of the event pre-push",
        ),
    ],
    Fault::RunsAttached => [
        (
            By::Check(CLAUDE),
            manifest("claude", "PermissionRequest", "async = true\n"),
            "claude.PermissionRequest.0.async",
            "claude.PermissionRequest.0.async: the rows of the event PermissionRequest may not \
             run detached",
        ),
    ],
    Fault::NeverBlocks => [
        (
            By::Check(GIT),
            manifest("git", "post-commit", "miss = \"allow\"\n"),
            "git.post-commit.0.miss",
            "git.post-commit.0.miss: the event post-commit does not block, so nothing answers a \
             miss",
        ),
    ],
    Fault::RunsDetached => [
        (
            By::Check(CLAUDE),
            manifest("claude", "PreToolUse", "async = true\nmiss = \"allow\"\n"),
            "claude.PreToolUse.0.miss",
            "claude.PreToolUse.0.miss: the row runs detached, so nothing answers its miss",
        ),
    ],
    Fault::EmptyRun => [
        (
            By::Check(GIT),
            manifest_of("[[git.pre-commit]]\nname = \"a\"\nrun = []\n"),
            "git.pre-commit.0.run",
            "git.pre-commit.0.run names no program; a row runs one",
        ),
    ],
    Fault::Missing(_) => [
        (
            By::Check(GIT),
            manifest_of("[[git.pre-commit]]\nrun = [\"a\"]\n"),
            "git.pre-commit.0",
            "git.pre-commit.0 has no name; every row has one",
        ),
        (
            By::Check(GIT),
            manifest_of("[[git.pre-commit]]\nname = \"a\"\n"),
            "git.pre-commit.0",
            "git.pre-commit.0 has no run; every row has one",
        ),
        (
            By::Check(GIT),
            manifest_of(&format!("{ROW}[[git.pre-commit]]\nname = \"b\"\n")),
            "git.pre-commit.1",
            "git.pre-commit.1 has no run; every row has one",
        ),
    ],
    Fault::BadName => [
        (
            By::Check(GIT),
            manifest_of("[[git.pre-commit]]\nname = \"a/b\"\nrun = [\"a\"]\n"),
            "git.pre-commit.0.name",
            "git.pre-commit.0.name is empty or holds a /, which joins full names",
        ),
        (
            By::Name,
            "name = \"a/b\"\n".into(),
            "name",
            "name is empty or holds a /, which joins full names",
        ),
        (
            By::Name,
            "name = \"\"\n".into(),
            "name",
            "name is empty or holds a /, which joins full names",
        ),
    ],
    Fault::Unnamed => [
        (
            By::Name,
            "x = 1\n".into(),
            "name",
            "the manifest has no name; every manifest has one",
        ),
    ],
    Fault::NamedTwice(_) => [
        (
            By::Check(GIT),
            manifest_of(&format!("{ROW}[[git.post-commit]]\nname = \"fmt\"\nrun = [\"b\"]\n")),
            "git.post-commit.0.name",
            "git.post-commit.0.name: another row of the manifest is named fmt",
        ),
    ],
}

#[test]
fn every_fixture_is_refused_with_its_variant_its_key_and_words() {
    for (variant, (by, text, key, words)) in fixtures() {
        let got = refused(&by, &text).expect("refused");
        assert_eq!(
            (got.0, got.1.as_str(), got.2.as_str()),
            (variant, key, words),
            "{text}"
        );
    }
}

/// The key and the debug words of the fault `check` refuses `text` with
/// against `declaration`.
fn fault(declaration: &str, text: &str) -> (String, String) {
    let (key, fault, _) = checked(declaration, text).expect("refused");
    (key, fault)
}

/// The events of a front that touch no path, and every key a row may not
/// hold there.
#[test]
fn paths_is_refused_on_each_event_that_touches_none() {
    for (declaration, front, events) in [
        (GIT, "git", &["pre-push", "post-commit"][..]),
        (
            CLAUDE,
            "claude",
            &["PreToolUse", "PermissionRequest", "Stop", "Notification"][..],
        ),
    ] {
        for event in events {
            let text = manifest(front, event, "paths = [\"*.rs\"]\n");
            assert_eq!(
                fault(declaration, &text),
                (
                    format!("{front}.{event}.0.paths"),
                    "PathsUntouched".to_owned()
                ),
                "{event}"
            );
        }
    }
}

#[test]
fn a_key_no_front_declared_is_refused_on_an_event_of_each_kind() {
    for (declaration, front, event) in [
        (GIT, "git", "pre-commit"),
        (GIT, "git", "pre-push"),
        (GIT, "git", "post-commit"),
        (CLAUDE, "claude", "PreToolUse"),
        (CLAUDE, "claude", "PermissionRequest"),
        (CLAUDE, "claude", "Stop"),
        (CLAUDE, "claude", "Notification"),
    ] {
        for key in ["shell", "once", "statusMessage", "timeout"] {
            let text = manifest(front, event, &format!("{key} = \"x\"\n"));
            assert_eq!(
                fault(declaration, &text),
                (format!("{front}.{event}.0.{key}"), "UnknownKey".to_owned()),
                "{event} {key}"
            );
        }
    }
}

#[test]
fn a_stdin_of_its_own_is_refused_for_each_word_and_for_none() {
    for word in ["none", "replay", "pass", "all"] {
        let text = manifest("git", "pre-push", &format!("stdin = \"{word}\"\n"));
        assert_eq!(
            fault(GIT, &text),
            ("git.pre-push.0.stdin".to_owned(), "StdinFixed".to_owned()),
            "{word}"
        );
    }
}

#[test]
fn a_stdin_the_platform_does_not_fix_is_read_for_each_word() {
    for word in ["none", "replay", "pass"] {
        let text = manifest_of(&format!("{ROW}stdin = \"{word}\"\n"));
        assert_eq!(checked(GIT, &text), None, "{word}");
    }
    let text = manifest_of(&format!("{ROW}stdin = \"all\"\n"));
    let (key, fault) = fault(GIT, &text);
    assert_eq!(key, "git.pre-commit.0.stdin");
    assert_eq!(
        fault,
        "WrongKind(BadValue { kind: \"one of none, replay, pass\", got: Text(\"all\") })"
    );
}

#[test]
fn a_text_key_a_front_declares_is_refused_for_a_number_a_boolean_and_a_list() {
    for (value, got) in [("1", "Int"), ("true", "Bool"), ("[\"a\"]", "List")] {
        let text = manifest_of(&format!("{ROW}colour = {value}\n"));
        let (key, fault) = fault(GIT, &text);
        assert_eq!(key, "git.pre-commit.0.colour", "{value}");
        assert_eq!(
            fault,
            format!("WrongKind(BadValue {{ kind: \"text\", got: {got} }})"),
            "{value}"
        );
    }
}

#[test]
fn an_event_that_is_no_array_of_tables_is_not_rows() {
    for event in ["git.pre-commit = 1\n", "[git.pre-commit]\nname = \"a\"\n"] {
        assert_eq!(
            fault(GIT, &manifest_of(event)),
            ("git.pre-commit".to_owned(), "NotRows".to_owned()),
            "{event}"
        );
    }
}

#[test]
fn a_row_with_no_name_and_no_run_is_refused_for_its_name_first() {
    let (key, fault) = fault(GIT, &manifest_of("[[git.pre-commit]]\nstdin = \"none\"\n"));
    assert_eq!(
        (key.as_str(), fault.as_str()),
        ("git.pre-commit.0", "Missing(\"name\")")
    );
}

#[test]
fn a_row_with_no_run_is_refused_on_each_event_it_stands_on() {
    for (declaration, front, event) in [
        (GIT, "git", "pre-push"),
        (GIT, "git", "post-commit"),
        (CLAUDE, "claude", "Stop"),
    ] {
        let text = manifest_of(&format!("[[{front}.{event}]]\nname = \"a\"\n"));
        assert_eq!(
            fault(declaration, &text),
            (format!("{front}.{event}.0"), "Missing(\"run\")".to_owned()),
            "{event}"
        );
    }
    let text = row("git", "pre-push", "");
    assert_eq!(checked(GIT, &manifest_of(&text)), None);
}
