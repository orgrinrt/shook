//! A `miss` on a row that stops nothing is refused, and the refusal says which
//! of its two causes it is: the event does not block, or the row runs
//! detached. Where both hold, it is the event.

#[path = "common/checked.rs"]
mod checked;
mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/front.rs"]
mod front;
#[path = "common/stack.rs"]
mod stack;

use checked::checked;
use declared::GIT;
use front::{CLAUDE, first_row, read};
use notko::{Maybe, Outcome};
use shook_schema::Fault;

fn manifest(front: &str, event: &str, extra: &str) -> String {
    format!("name = \"m\"\n\n[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

/// The key, the fault and the words `checked` answers for `extra` on the row
/// of `event`, which it refuses.
fn refused(declaration: &str, front: &str, event: &str, extra: &str) -> (String, String, String) {
    checked(declaration, &manifest(front, event, extra)).expect("refused")
}

#[test]
fn a_miss_on_an_event_that_does_not_block_says_the_event_does_not() {
    for (event, extra) in [("Stop", "miss = \"refuse\"\n"), ("Notification", "miss = \"allow\"\n")]
    {
        let (key, fault, said) = refused(CLAUDE, "claude", event, extra);
        assert_eq!(key, format!("claude.{event}.0.miss"), "{extra}");
        assert_eq!(fault, "NeverBlocks", "{extra}");
        assert_eq!(
            said,
            format!(
                "claude.{event}.0.miss: the event {event} does not block, so nothing answers a miss"
            ),
            "{extra}"
        );
    }
}

#[test]
fn a_miss_on_a_detached_row_of_a_blocking_event_says_the_row_runs_detached() {
    for extra in ["async = true\nmiss = \"refuse\"\n", "miss = \"allow\"\nasync = true\n"] {
        let (key, fault, said) = refused(CLAUDE, "claude", "PreToolUse", extra);
        assert_eq!(key, "claude.PreToolUse.0.miss", "{extra}");
        assert_eq!(fault, "RunsDetached", "{extra}");
        assert_eq!(
            said, "claude.PreToolUse.0.miss: the row runs detached, so nothing answers its miss",
            "{extra}"
        );
    }
}

#[test]
fn a_miss_where_both_hold_says_the_event_does_not_block() {
    for extra in ["async = true\nmiss = \"allow\"\n", "miss = \"allow\"\nasync = true\n"] {
        let (key, fault, _) = refused(CLAUDE, "claude", "Notification", extra);
        assert_eq!(key, "claude.Notification.0.miss", "{extra}");
        assert_eq!(fault, "NeverBlocks", "{extra}");
    }
}

#[test]
fn the_row_reader_answers_the_fault_by_its_type() {
    for (event, extra, want) in [
        ("Stop", "miss = \"refuse\"\n", Fault::NeverBlocks),
        (
            "Notification",
            "async = true\nmiss = \"allow\"\n",
            Fault::NeverBlocks,
        ),
        (
            "PreToolUse",
            "async = true\nmiss = \"allow\"\n",
            Fault::RunsDetached,
        ),
    ] {
        first_row(
            CLAUDE,
            &manifest("claude", event, extra),
            event,
            |row, rule| {
                let Outcome::Err(bad) = row.miss(rule) else {
                    panic!("{event}: {extra}: the miss is refused");
                };
                assert_eq!(bad.fault(), want, "{event}: {extra}");
            },
        );
    }
}

#[test]
fn the_same_rows_with_no_miss_answer_none_where_nothing_stops() {
    for (event, extra) in [
        ("Stop", ""),
        ("Notification", "async = true\n"),
        ("PreToolUse", "async = true\n"),
    ] {
        first_row(
            CLAUDE,
            &manifest("claude", event, extra),
            event,
            |row, rule| {
                assert_eq!(read(row.miss(rule)), Maybe::Isnt, "{event}: {extra}");
            },
        );
    }
}

#[test]
fn the_cause_is_the_event_s_alone_under_a_front_whose_events_never_detach() {
    let (key, fault, said) = refused(GIT, "git", "post-commit", "miss = \"allow\"\n");
    assert_eq!(key, "git.post-commit.0.miss");
    assert_eq!(fault, "NeverBlocks");
    assert!(
        said.contains("the event post-commit does not block"),
        "{said}"
    );
}
