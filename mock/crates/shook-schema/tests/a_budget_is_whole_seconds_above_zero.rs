//! A row's `budget` is the whole seconds it may run, a whole number above 0,
//! read through renki-config's `Int` into a `Budget`.

#[path = "common/checked.rs"]
mod checked;
mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/front.rs"]
mod front;
#[path = "common/stack.rs"]
mod stack;

use core::time::Duration;

use checked::checked;
use declared::GIT;
use front::{CLAUDE, first_row, read};
use notko::{Maybe, Outcome};
use shook_schema::Budget;

fn manifest(extra: &str) -> String {
    format!("name = \"m\"\n\n[[claude.PreToolUse]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

#[test]
fn a_budget_is_read_back_as_its_seconds_and_its_time() {
    let text = manifest("budget = 30\n");
    assert_eq!(checked(CLAUDE, &text), None);
    first_row(CLAUDE, &text, "PreToolUse", |row, _| {
        let Outcome::Ok(Maybe::Is(budget)) = row.budget() else {
            panic!("the budget reads");
        };
        assert_eq!(budget.secs().get(), 30);
        assert_eq!(budget.duration(), Duration::from_secs(30));
        assert_eq!(budget.to_string(), "30s");
    });
}

#[test]
fn a_row_with_no_budget_has_none() {
    first_row(CLAUDE, &manifest(""), "PreToolUse", |row, _| {
        assert_eq!(read(row.budget()), Maybe::Isnt);
    });
}

#[test]
fn a_budget_that_is_no_duration_is_refused() {
    for value in ["\"5s\"", "\"30\"", "true", "[30]", "0", "-1", "4294967296"] {
        let (key, fault, said) =
            checked(CLAUDE, &manifest(&format!("budget = {value}\n"))).expect("refused");
        assert_eq!(key, "claude.PreToolUse.0.budget", "{value}");
        assert!(fault.starts_with("WrongKind"), "{value}: {fault}");
        assert!(said.contains(Budget::name()), "{value}: {said}");
    }
}

#[test]
fn the_most_seconds_a_budget_holds_is_read() {
    let text = manifest("budget = 4294967295\n");
    assert_eq!(checked(CLAUDE, &text), None);
}

#[test]
fn a_budget_reads_the_same_on_a_front_with_no_detached_event() {
    let text = "name = \"m\"\n\n[[git.post-commit]]\nname = \"a\"\nrun = [\"a\"]\nbudget = 1\n";
    assert_eq!(checked(GIT, text), None);
    let (_, fault, _) = checked(GIT, &text.replace("budget = 1", "budget = 0")).expect("refused");
    assert!(fault.starts_with("WrongKind"), "{fault}");
}
