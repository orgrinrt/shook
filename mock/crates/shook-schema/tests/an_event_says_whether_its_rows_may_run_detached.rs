//! A front's declaration marks the events a row may run detached on, and a
//! row's `async` is read only on those.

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
use declared::{GIT, declared};
use front::{CLAUDE, first_row, read};
use refusal::refusal;

fn manifest(rows: &str) -> String {
    format!("name = \"m\"\n\n{rows}")
}

#[test]
fn a_declaration_reads_back_whether_each_event_lets_a_row_detach() {
    declared(CLAUDE, |d| {
        assert!(d.event("PreToolUse").unwrap().may_detach());
        assert!(!d.event("PermissionRequest").unwrap().may_detach());
        assert!(!d.event("Stop").unwrap().may_detach());
        assert!(d.event("Notification").unwrap().may_detach());
    });
}

#[test]
fn an_event_s_mark_that_is_no_boolean_is_refused_where_it_stands() {
    let text = CLAUDE.replacen("async = true", "async = \"yes\"", 1);
    let (key, said) = refusal(&text);
    assert_eq!(key, "events.PreToolUse.async");
    assert!(said.contains("is not bool"), "{said}");
}

#[test]
fn a_row_s_async_is_read_back_and_is_false_where_absent() {
    let rows = "[[claude.PreToolUse]]\nname = \"a\"\nrun = [\"a\"]\nasync = true\n\
                [[claude.Notification]]\nname = \"b\"\nrun = [\"b\"]\n";
    let text = manifest(rows);
    assert_eq!(checked(CLAUDE, &text), None);
    first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
        assert!(read(row.detached(rule)));
    });
    first_row(CLAUDE, &text, "Notification", |row, rule| {
        assert!(!read(row.detached(rule)));
    });
}

#[test]
fn a_row_s_async_on_an_event_whose_rows_may_not_detach_is_refused_by_name() {
    for (event, value) in [("PermissionRequest", "true"), ("Stop", "true"), ("Stop", "false")] {
        let text = manifest(&format!(
            "[[claude.{event}]]\nname = \"a\"\nrun = [\"a\"]\nasync = {value}\n"
        ));
        let (key, fault, said) = checked(CLAUDE, &text).expect("refused");
        assert_eq!(key, format!("claude.{event}.0.async"));
        assert_eq!(fault, "RunsAttached");
        assert!(said.contains(event), "{said}");
    }
}

#[test]
fn a_row_s_async_that_is_no_boolean_is_refused() {
    let text = manifest("[[claude.PreToolUse]]\nname = \"a\"\nrun = [\"a\"]\nasync = \"yes\"\n");
    let (key, fault, _) = checked(CLAUDE, &text).expect("refused");
    assert_eq!(key, "claude.PreToolUse.0.async");
    assert!(fault.starts_with("WrongKind"), "{fault}");
}

#[test]
fn a_front_may_not_declare_async_as_a_key_of_its_own() {
    let (key, said) = refusal(&format!("{CLAUDE}[row.async]\nkind = \"bool\"\n"));
    assert_eq!(key, "row.async.kind");
    assert!(said.contains("base key"), "{said}");
}

#[test]
fn an_event_that_says_nothing_lets_no_row_detach() {
    declared(GIT, |d| {
        for event in ["pre-commit", "pre-push", "post-commit"] {
            assert!(!d.event(event).unwrap().may_detach(), "{event}");
        }
    });
}
