//! A `budget` is read through renki-config's `Int`, and a value that is no
//! whole number of seconds a `Budget` holds is refused: a fraction, an
//! exponent, a text with a unit, a number outside what a `u32` holds. A number
//! past 64 bits, and a key named twice on a row, never reach this crate: the
//! store's parse refuses the document.

#[path = "common/checked.rs"]
mod checked;
mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/front.rs"]
mod front;
#[path = "common/parsed.rs"]
mod parsed;
#[path = "common/stack.rs"]
mod stack;

use checked::checked;
use declared::GIT;
use front::{CLAUDE, first_row, read};
use notko::{Maybe, Outcome};
use parsed::parse_refusal;
use shook_schema::Budget;

fn manifest(extra: &str) -> String {
    format!("name = \"m\"\n\n[[claude.PreToolUse]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

const KEY: &str = "claude.PreToolUse.0.budget";

#[test]
fn a_fraction_and_an_exponent_are_refused_as_the_text_the_store_hands_over() {
    for value in ["1.5", "1e3", "30.0", "0.5"] {
        let (key, fault, said) =
            checked(CLAUDE, &manifest(&format!("budget = {value}\n"))).expect("refused");
        assert_eq!(key, KEY, "{value}");
        assert_eq!(
            fault,
            format!(
                "WrongKind(BadValue {{ kind: \"{}\", got: Text(\"{value}\") }})",
                Budget::name()
            ),
            "{value}"
        );
        assert_eq!(
            said,
            format!("{KEY}: \"{value}\" is not {}", Budget::name()),
            "{value}"
        );
    }
}

#[test]
fn a_text_with_a_unit_or_spaces_is_refused() {
    for value in ["5s", "5m", "500ms", "1 hour", "30 s", " 30"] {
        let (key, fault, said) =
            checked(CLAUDE, &manifest(&format!("budget = \"{value}\"\n"))).expect("refused");
        assert_eq!(key, KEY, "{value}");
        assert!(fault.starts_with("WrongKind"), "{value}: {fault}");
        assert_eq!(
            said,
            format!("{KEY}: \"{value}\" is not {}", Budget::name()),
            "{value}"
        );
    }
}

#[test]
fn the_most_and_the_least_an_i64_holds_are_refused_as_integers_no_budget_is() {
    for value in ["9223372036854775807", "-9223372036854775808", "4294967296", "-1", "0"] {
        let (key, fault, said) =
            checked(CLAUDE, &manifest(&format!("budget = {value}\n"))).expect("refused");
        assert_eq!(key, KEY, "{value}");
        assert!(fault.starts_with("WrongKind"), "{value}: {fault}");
        assert_eq!(
            said,
            format!("{KEY}: an integer is not {}", Budget::name()),
            "{value}"
        );
    }
}

#[test]
fn the_same_values_are_refused_under_a_front_with_no_detached_event() {
    for value in ["1.5", "\"5s\"", "9223372036854775807", "0"] {
        let text = format!(
            "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\nbudget = {value}\n"
        );
        let (key, fault, _) = checked(GIT, &text).expect("refused");
        assert_eq!(key, "git.pre-commit.0.budget", "{value}");
        assert!(fault.starts_with("WrongKind"), "{value}: {fault}");
    }
}

#[test]
fn the_one_row_reader_answers_the_refusal_where_the_key_is_read_alone() {
    for value in ["1.5", "\"5s\"", "0"] {
        first_row(
            CLAUDE,
            &manifest(&format!("budget = {value}\n")),
            "PreToolUse",
            |row, _| {
                assert!(matches!(row.budget(), Outcome::Err(_)), "{value}");
            },
        );
    }
    first_row(CLAUDE, &manifest(""), "PreToolUse", |row, _| {
        assert_eq!(read(row.budget()), Maybe::Isnt);
    });
}

#[test]
fn a_number_past_64_bits_is_refused_by_the_store_before_a_stack_is_built() {
    assert_eq!(
        parse_refusal(&manifest("budget = 9223372036854775807\n")),
        None
    );
    for value in ["9223372036854775808", "18446744073709551616", "-9223372036854775809"] {
        assert_eq!(
            parse_refusal(&manifest(&format!("budget = {value}\n"))),
            Some("not a document, at line 6".to_owned()),
            "{value}"
        );
    }
}

#[test]
fn a_key_named_twice_on_a_row_is_refused_by_the_store_at_the_second() {
    assert_eq!(parse_refusal(&manifest("budget = 1\n")), None);
    for extra in [
        "budget = 1\nbudget = 2\n",
        "budget = 1\nbudget = 1\n",
        "miss = \"allow\"\nmiss = \"refuse\"\n",
        "async = true\nasync = false\n",
    ] {
        assert_eq!(
            parse_refusal(&manifest(extra)),
            Some("not a document, at line 7".to_owned()),
            "{extra}"
        );
    }
}
