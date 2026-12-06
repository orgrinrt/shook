//! A closed word read into its variant: the one map from a word of a set
//! renki-config's `choices!` declares to the enum that carries it.

use notko::Outcome;
use renki_config::{BadValue, Choice, Choices, Got, Kind, Literal, Store};

/// An enum whose variants are the words of the set `Self::Words`, one a word.
pub(crate) trait Word: Copy + 'static {
    /// The set its words are declared in.
    type Words: Choices;
    /// Every variant, in the order `Words` names their words.
    const VARIANTS: &'static [Self];

    /// The word, as a manifest spells it.
    fn spelt(self) -> &'static str;
}

/// The variant a store's literal names, read as one of `W::Words` by
/// renki-config's `Choice`, or the refusal naming the words.
pub(crate) fn read<'a, W: Word, St: Store>(lit: Literal<'a, St>) -> Outcome<W, BadValue<'a>> {
    match Choice::<W::Words>::from_literal::<St>(lit) {
        Outcome::Ok(word) => {
            match W::VARIANTS.iter().copied().find(|v| v.spelt() == word) {
                Some(variant) => Outcome::Ok(variant),
                None => Outcome::Err(BadValue::new(W::Words::NAME, Got::Text(word))),
            }
        },
        Outcome::Err(bad) => Outcome::Err(bad),
    }
}
