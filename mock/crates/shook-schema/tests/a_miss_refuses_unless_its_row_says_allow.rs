//! A row says what its crash or its time-out answers to a blocking event,
//! `refuse` or `allow`, through renki-config's `Choice`; a row that says
//! nothing refuses, and a row that stops nothing says nothing.

#[path = "common/checked.rs"]
mod checked;
mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/front.rs"]
mod front;
#[path = "common/refusal.rs"]
mod refusal;
#[path = "common/stack.rs"]
mod stack;

use checked::checked;
use declared::GIT;
use front::{CLAUDE, first_row, read};
use notko::{Maybe, Outcome};
use refusal::refusal;
use renki_config::{BadValue, Choices, Got, Literal};
use renki_manifest::Toml;
use shook_schema::{Miss, MissWords};

fn manifest(event: &str, extra: &str) -> String {
    format!("name = \"m\"\n\n[[claude.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

#[test]
fn every_variant_s_word_is_one_of_the_declared_set_in_its_order() {
    let words: Vec<&str> = Miss::ALL.iter().map(|m| m.word()).collect();
    assert_eq!(words, MissWords::OPTIONS);
    assert_eq!(MissWords::NAME, "one of refuse, allow");
}

#[test]
fn each_word_reads_as_its_variant() {
    for miss in Miss::ALL {
        assert_eq!(
            Miss::from_literal::<Toml>(Literal::Str(miss.word())),
            Outcome::Ok(miss)
        );
        assert_eq!(miss.to_string(), miss.word());
    }
}

#[test]
fn a_row_with_each_miss_word_reads_it_back() {
    for miss in Miss::ALL {
        let text = manifest("PreToolUse", &format!("miss = \"{}\"\n", miss.word()));
        assert_eq!(checked(CLAUDE, &text), None);
        first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
            assert_eq!(read(row.miss(rule)), Maybe::Is(miss));
        });
    }
}

#[test]
fn an_unknown_word_is_refused_as_outside_its_choice() {
    assert_eq!(
        Miss::from_literal::<Toml>(Literal::Str("ignore")),
        Outcome::Err(BadValue::new(MissWords::NAME, Got::Text("ignore")))
    );
    assert_eq!(
        Miss::from_literal::<Toml>(Literal::Bool(true)),
        Outcome::Err(BadValue::new(MissWords::NAME, Got::Bool))
    );
    let text = manifest("PreToolUse", "miss = \"ignore\"\n");
    let (key, fault, said) = checked(CLAUDE, &text).expect("refused");
    assert_eq!(key, "claude.PreToolUse.0.miss");
    assert!(fault.starts_with("WrongKind"), "{fault}");
    assert!(said.contains(MissWords::NAME), "{said}");
}

#[test]
fn a_row_on_a_blocking_event_with_no_miss_refuses() {
    for event in ["PreToolUse", "PermissionRequest"] {
        let text = manifest(event, "");
        first_row(CLAUDE, &text, event, |row, rule| {
            assert_eq!(read(row.miss(rule)), Maybe::Is(Miss::Refuse));
        });
    }
    let text = manifest("PreToolUse", "async = false\n");
    first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
        assert_eq!(read(row.miss(rule)), Maybe::Is(Miss::Refuse));
    });
}

#[test]
fn a_row_that_stops_nothing_answers_no_miss() {
    let text = manifest("Stop", "");
    first_row(CLAUDE, &text, "Stop", |row, rule| {
        assert_eq!(read(row.miss(rule)), Maybe::Isnt);
    });
    let text = manifest("PreToolUse", "async = true\n");
    first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
        assert_eq!(read(row.miss(rule)), Maybe::Isnt);
    });
}

#[test]
fn a_miss_on_a_row_that_stops_nothing_is_refused() {
    for (event, extra) in [
        ("Stop", "miss = \"refuse\"\n"),
        ("Notification", "miss = \"allow\"\n"),
        ("PreToolUse", "async = true\nmiss = \"refuse\"\n"),
        ("PreToolUse", "miss = \"allow\"\nasync = true\n"),
    ] {
        let (key, fault, _) = checked(CLAUDE, &manifest(event, extra)).expect("refused");
        assert_eq!(key, format!("claude.{event}.0.miss"), "{extra}");
        assert_eq!(fault, "StopsNothing", "{extra}");
    }
}

#[test]
fn a_declaration_names_no_default_for_a_miss() {
    let text = CLAUDE.replacen("async = true", "miss = \"allow\"", 1);
    assert_eq!(refusal(&text).0, "events.PreToolUse.miss");
}

#[test]
fn a_row_with_no_miss_refuses_whatever_its_front() {
    let text = "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\n";
    first_row(GIT, text, "pre-commit", |row, rule| {
        assert_eq!(read(row.miss(rule)), Maybe::Is(Miss::Refuse));
    });
}
