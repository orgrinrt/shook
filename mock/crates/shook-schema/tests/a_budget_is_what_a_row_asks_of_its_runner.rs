//! A `budget` is what a row asks of the runner that reads it, whatever the
//! host of its front does: it is read on a row that runs detached and on a row
//! of a front whose host sets no time limit.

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

/// A row of `event` of `front` that carries `extra`, then a `budget` of 17.
fn manifest(front: &str, event: &str, extra: &str) -> String {
    format!(
        "name = \"m\"\n\n[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}budget = 17\n"
    )
}

#[test]
fn a_budget_is_read_back_on_a_detached_row() {
    for event in ["PreToolUse", "Notification"] {
        let text = manifest("claude", event, "async = true\n");
        assert_eq!(checked(CLAUDE, &text), None, "{event}");
        first_row(CLAUDE, &text, event, |row, rule| {
            assert!(read(row.detached(rule)), "{event}");
            let Outcome::Ok(Maybe::Is(budget)) = row.budget() else {
                panic!("{event}: the budget reads");
            };
            assert_eq!(budget.secs().get(), 17, "{event}");
        });
    }
}

#[test]
fn a_budget_is_read_back_on_a_row_of_each_front_the_tests_declare() {
    for (declaration, front, event) in [
        (CLAUDE, "claude", "PreToolUse"),
        (CLAUDE, "claude", "PermissionRequest"),
        (CLAUDE, "claude", "Stop"),
        (GIT, "git", "pre-commit"),
        (GIT, "git", "pre-push"),
        (GIT, "git", "post-commit"),
    ] {
        let text = manifest(front, event, "");
        assert_eq!(checked(declaration, &text), None, "{front}.{event}");
        first_row(declaration, &text, event, |row, _| {
            let Outcome::Ok(Maybe::Is(budget)) = row.budget() else {
                panic!("{front}.{event}: the budget reads");
            };
            assert_eq!(budget.secs().get(), 17, "{front}.{event}");
        });
    }
}
