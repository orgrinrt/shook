//! Every variant of `Fault` has a fixture that is refused with it, at the key
//! it stands at and with its words, and the places a variant stands at that
//! were tested at one event or one value are refused at each.

#[path = "common/claude.rs"]
mod claude;
#[path = "common/git.rs"]
mod git;

use claude::CLAUDE;
use git::GIT;
use notko::Outcome;
use shook_schema::{Fault, check, manifest_name};
use shook_schema_testing::{declared, stack};

/// The variant's name. No arm but the variants, so a variant added stops the
/// build here until it has a fixture below.
fn variant(fault: &Fault<'_>) -> &'static str {
    match fault {
        Fault::UnknownEvent => "UnknownEvent",
        Fault::UnknownKey => "UnknownKey",
        Fault::NotRows => "NotRows",
        Fault::WrongKind(_) => "WrongKind",
        Fault::PathsUntouched => "PathsUntouched",
        Fault::StdinFixed => "StdinFixed",
        Fault::RunsAttached => "RunsAttached",
        Fault::NeverBlocks => "NeverBlocks",
        Fault::RunsDetached => "RunsDetached",
        Fault::EmptyRun => "EmptyRun",
        Fault::Missing(_) => "Missing",
        Fault::BadName => "BadName",
        Fault::Unnamed => "Unnamed",
        Fault::NamedTwice(_) => "NamedTwice",
    }
}

const VARIANTS: [&str; 14] = [
    "UnknownEvent",
    "UnknownKey",
    "NotRows",
    "WrongKind",
    "PathsUntouched",
    "StdinFixed",
    "RunsAttached",
    "NeverBlocks",
    "RunsDetached",
    "EmptyRun",
    "Missing",
    "BadName",
    "Unnamed",
    "NamedTwice",
];

/// The variant, the key and the words `check` refuses the manifest `manifest`
/// with, against the declaration `declaration`; none where it passes.
fn refused(declaration: &str, manifest: &str) -> Option<(&'static str, String, String)> {
    declared(declaration, |d| {
        stack(&[("shook.toml", manifest)], |s| {
            match check(d, s) {
                Outcome::Ok(()) => None,
                Outcome::Err(bad) => {
                    Some((variant(&bad.fault()), bad.key().to_owned(), bad.to_string()))
                },
            }
        })
    })
}

/// The same for the refusal of the manifest's own name.
fn unnamed(manifest: &str) -> Option<(&'static str, String, String)> {
    stack(&[("shook.toml", manifest)], |s| {
        match manifest_name(s) {
            Outcome::Ok(_) => None,
            Outcome::Err(bad) => {
                Some((variant(&bad.fault()), bad.key().to_owned(), bad.to_string()))
            },
        }
    })
}

fn manifest(rows: &str) -> String {
    format!("name = \"m\"\n\n{rows}")
}

const ROW: &str = "[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\n";

/// A fixture of each variant `check` answers: the declaration, the manifest,
/// the variant, the key and the words.
fn fixtures() -> Vec<(&'static str, String, &'static str, &'static str, String)> {
    let row = |event: &str, extra: &str| {
        manifest(&format!(
            "[[{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}"
        ))
    };
    vec![
        (
            GIT,
            row("git.pre-rebase", ""),
            "UnknownEvent",
            "git.pre-rebase.0.name",
            "git.pre-rebase.0.name: the front declares no event pre-rebase".into(),
        ),
        (
            GIT,
            manifest(&format!("{ROW}matcher = \"x\"\n")),
            "UnknownKey",
            "git.pre-commit.0.matcher",
            "git.pre-commit.0.matcher is neither a base key nor a key the front declares".into(),
        ),
        (
            GIT,
            "name = \"m\"\ngit = 1\n".into(),
            "NotRows",
            "git",
            "git holds no array of tables, which rows are".into(),
        ),
        (
            GIT,
            manifest(&format!("{ROW}answers = \"yes\"\n")),
            "WrongKind",
            "git.pre-commit.0.answers",
            "git.pre-commit.0.answers: \"yes\" is not bool".into(),
        ),
        (
            GIT,
            row("git.pre-push", "paths = [\"*\"]\n"),
            "PathsUntouched",
            "git.pre-push.0.paths",
            "git.pre-push.0.paths: the event pre-push touches no paths".into(),
        ),
        (
            GIT,
            row("git.pre-push", "stdin = \"none\"\n"),
            "StdinFixed",
            "git.pre-push.0.stdin",
            "git.pre-push.0.stdin: the platform fixes the stdin of the event pre-push".into(),
        ),
        (
            CLAUDE,
            row("claude.PermissionRequest", "async = true\n"),
            "RunsAttached",
            "claude.PermissionRequest.0.async",
            "claude.PermissionRequest.0.async: the rows of the event PermissionRequest may not \
             run detached"
                .into(),
        ),
        (
            GIT,
            row("git.post-commit", "miss = \"allow\"\n"),
            "NeverBlocks",
            "git.post-commit.0.miss",
            "git.post-commit.0.miss: the event post-commit does not block, so nothing answers a \
             miss"
                .into(),
        ),
        (
            CLAUDE,
            row("claude.PreToolUse", "async = true\nmiss = \"allow\"\n"),
            "RunsDetached",
            "claude.PreToolUse.0.miss",
            "claude.PreToolUse.0.miss: the row runs detached, so nothing answers its miss".into(),
        ),
        (
            GIT,
            manifest("[[git.pre-commit]]\nname = \"a\"\nrun = []\n"),
            "EmptyRun",
            "git.pre-commit.0.run",
            "git.pre-commit.0.run names no program; a row runs one".into(),
        ),
        (
            GIT,
            manifest("[[git.pre-commit]]\nrun = [\"a\"]\n"),
            "Missing",
            "git.pre-commit.0",
            "git.pre-commit.0 has no name; every row has one".into(),
        ),
        (
            GIT,
            manifest("[[git.pre-commit]]\nname = \"a/b\"\nrun = [\"a\"]\n"),
            "BadName",
            "git.pre-commit.0.name",
            "git.pre-commit.0.name is empty or holds a /, which joins full names".into(),
        ),
        (
            GIT,
            manifest(&format!(
                "{ROW}[[git.post-commit]]\nname = \"fmt\"\nrun = [\"b\"]\n"
            )),
            "NamedTwice",
            "git.post-commit.0.name",
            "git.post-commit.0.name: another row of the manifest is named fmt".into(),
        ),
    ]
}

#[test]
fn every_variant_has_a_fixture_refused_with_its_key_and_words() {
    let mut held = Vec::new();
    for (declaration, text, want, key, words) in fixtures() {
        let got = refused(declaration, &text).expect("refused");
        assert_eq!(
            (got.0, got.1.as_str(), got.2.as_str()),
            (want, key, words.as_str())
        );
        held.push(got.0);
    }
    let got = unnamed("x = 1\n").expect("refused");
    assert_eq!(
        (got.0, got.1.as_str(), got.2.as_str()),
        (
            "Unnamed",
            "name",
            "the manifest has no name; every manifest has one"
        )
    );
    held.push(got.0);
    for name in VARIANTS {
        assert!(held.contains(&name), "{name} has a fixture");
    }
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
            let text = manifest(&format!(
                "[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\npaths = [\"*.rs\"]\n"
            ));
            let got = refused(declaration, &text).expect("refused");
            assert_eq!(
                (got.0, got.1.as_str()),
                (
                    "PathsUntouched",
                    format!("{front}.{event}.0.paths").as_str()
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
            let text = manifest(&format!(
                "[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{key} = \"x\"\n"
            ));
            let got = refused(declaration, &text).expect("refused");
            assert_eq!(
                (got.0, got.1.as_str()),
                ("UnknownKey", format!("{front}.{event}.0.{key}").as_str()),
                "{event} {key}"
            );
        }
    }
}

#[test]
fn a_stdin_of_its_own_is_refused_for_each_word_and_for_none() {
    for word in ["none", "replay", "pass", "all"] {
        let text = manifest(&format!(
            "[[git.pre-push]]\nname = \"a\"\nrun = [\"a\"]\nstdin = \"{word}\"\n"
        ));
        let got = refused(GIT, &text).expect("refused");
        assert_eq!(
            (got.0, got.1.as_str()),
            ("StdinFixed", "git.pre-push.0.stdin"),
            "{word}"
        );
    }
}

#[test]
fn a_stdin_the_platform_does_not_fix_is_read_for_each_word() {
    for word in ["none", "replay", "pass"] {
        let text = manifest(&format!("{ROW}stdin = \"{word}\"\n"));
        assert_eq!(refused(GIT, &text), None, "{word}");
    }
    let text = manifest(&format!("{ROW}stdin = \"all\"\n"));
    let got = refused(GIT, &text).expect("refused");
    assert_eq!(
        (got.0, got.1.as_str()),
        ("WrongKind", "git.pre-commit.0.stdin")
    );
}

#[test]
fn a_text_key_a_front_declares_is_refused_for_a_number_a_boolean_and_a_list() {
    for value in ["1", "true", "[\"a\"]"] {
        let text = manifest(&format!("{ROW}colour = {value}\n"));
        let got = refused(GIT, &text).expect("refused");
        assert_eq!(
            (got.0, got.1.as_str()),
            ("WrongKind", "git.pre-commit.0.colour"),
            "{value}"
        );
    }
}

#[test]
fn an_event_that_is_no_array_of_tables_is_not_rows() {
    for event in ["git.pre-commit = 1\n", "[git.pre-commit]\nname = \"a\"\n"] {
        let got = refused(GIT, &manifest(event)).expect("refused");
        assert_eq!(
            (got.0, got.1.as_str()),
            ("NotRows", "git.pre-commit"),
            "{event}"
        );
    }
}

#[test]
fn the_manifest_s_name_outside_its_grammar_is_a_bad_name() {
    for name in ["", "a/b"] {
        let got = unnamed(&format!("name = \"{name}\"\n")).expect("refused");
        assert_eq!((got.0, got.1.as_str()), ("BadName", "name"), "{name:?}");
    }
}
