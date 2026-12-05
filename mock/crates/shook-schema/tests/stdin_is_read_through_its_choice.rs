//! `Stdin`'s words are the set `StdinWords` declares through renki-config's
//! `choices!`, and a literal is read through `Choice` into its variant.

use notko::Outcome;
use renki_config::{BadValue, Choices, Got, Literal};
use renki_manifest::Toml;
use shook_schema::{Stdin, StdinWords};

fn read(lit: Literal<'_, Toml>) -> Outcome<Stdin, BadValue<'_>> {
    Stdin::from_literal::<Toml>(lit)
}

#[test]
fn every_variant_s_word_is_one_of_the_declared_set_in_its_order() {
    let words: Vec<&str> = Stdin::ALL.iter().map(|s| s.word()).collect();
    assert_eq!(words, StdinWords::OPTIONS);
}

#[test]
fn the_set_names_itself_as_renki_config_names_a_choice() {
    assert_eq!(StdinWords::NAME, "one of none, replay, pass");
}

#[test]
fn each_word_reads_as_its_variant() {
    for stdin in Stdin::ALL {
        assert_eq!(read(Literal::Str(stdin.word())), Outcome::Ok(stdin));
        assert_eq!(stdin.to_string(), stdin.word());
    }
}

#[test]
fn a_word_outside_the_set_is_refused_naming_the_set() {
    assert_eq!(
        read(Literal::Str("all")),
        Outcome::Err(BadValue::new(StdinWords::NAME, Got::Text("all")))
    );
}

#[test]
fn a_value_that_is_no_text_is_refused_naming_the_set() {
    assert_eq!(
        read(Literal::Bool(true)),
        Outcome::Err(BadValue::new(StdinWords::NAME, Got::Bool))
    );
    assert_eq!(
        read(Literal::Int(1)),
        Outcome::Err(BadValue::new(StdinWords::NAME, Got::Int))
    );
}
