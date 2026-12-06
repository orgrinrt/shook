//! A miss word is read as renki-config's `Choice` reads it: in the case it is
//! declared in, with the spaces around it left out, and a row that is not
//! detached on a blocking event reads its `allow` back.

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
use renki_config::{BadValue, Choices, Got, Literal};
use renki_manifest::Toml;
use shook_schema::{Miss, MissWords};

fn manifest(extra: &str) -> String {
    format!("name = \"m\"\n\n[[claude.PreToolUse]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

#[test]
fn a_word_in_another_case_or_with_a_space_inside_is_refused() {
    for word in ["Allow", "ALLOW", "Refuse", "al low", "allow!"] {
        assert_eq!(
            Miss::from_literal::<Toml>(Literal::Str(word)),
            Outcome::Err(BadValue::new(MissWords::NAME, Got::Text(word))),
            "{word}"
        );
        let (key, fault, said) =
            checked(CLAUDE, &manifest(&format!("miss = \"{word}\"\n"))).expect("refused");
        assert_eq!(key, "claude.PreToolUse.0.miss", "{word}");
        assert!(fault.starts_with("WrongKind"), "{word}: {fault}");
        assert_eq!(
            said,
            format!(
                "claude.PreToolUse.0.miss: \"{word}\" is not {}",
                MissWords::NAME
            ),
            "{word}"
        );
    }
}

#[test]
fn the_same_words_are_read_the_same_under_another_front() {
    let row = |word: &str| {
        format!(
            "name = \"m\"\n\n[[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\nmiss = \"{word}\"\n"
        )
    };
    assert_eq!(checked(GIT, &row("allow")), None);
    assert_eq!(checked(GIT, &row(" allow ")), None);
    let (key, fault, _) = checked(GIT, &row("Allow")).expect("refused");
    assert_eq!(key, "git.pre-commit.0.miss");
    assert!(fault.starts_with("WrongKind"), "{fault}");
}

#[test]
fn the_spaces_around_a_word_are_left_out_and_it_reads_as_the_word() {
    for (spelt, miss) in
        [(" allow", Miss::Allow), ("allow ", Miss::Allow), ("  refuse  ", Miss::Refuse)]
    {
        assert_eq!(
            Miss::from_literal::<Toml>(Literal::Str(spelt)),
            Outcome::Ok(miss)
        );
        let text = manifest(&format!("miss = \"{spelt}\"\n"));
        assert_eq!(checked(CLAUDE, &text), None, "{spelt:?}");
        first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
            assert_eq!(read(row.miss(rule)), Maybe::Is(miss), "{spelt:?}");
        });
    }
}

#[test]
fn an_allow_on_a_row_that_says_it_is_not_detached_reads_back_as_allow() {
    let text = manifest("miss = \"allow\"\nasync = false\n");
    assert_eq!(checked(CLAUDE, &text), None);
    first_row(CLAUDE, &text, "PreToolUse", |row, rule| {
        assert!(!read(row.detached(rule)));
        assert_eq!(read(row.miss(rule)), Maybe::Is(Miss::Allow));
    });
}
