//! What a row reads on its stdin, a closed word a row and a declaration read.

use core::fmt;

use notko::Outcome;
use renki_config::{BadValue, Literal, Store, choices};

use crate::word::{Word, read};

choices!(StdinWords = "none" | "replay" | "pass");

/// What a row reads on its stdin: `none`, nothing; `replay`, its own copy of
/// the event's stdin, read once; `pass`, the event's stdin as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stdin {
    /// The row reads nothing.
    None,
    /// The event's stdin is read once and every row reads its own copy.
    Replay,
    /// Rows inherit the event's stdin as it is.
    Pass,
}

impl Stdin {
    /// Every variant, in the order `StdinWords` names their words.
    pub const ALL: [Stdin; 3] = [Stdin::None, Stdin::Replay, Stdin::Pass];

    /// The word, as a manifest spells it.
    pub const fn word(self) -> &'static str {
        match self {
            Stdin::None => "none",
            Stdin::Replay => "replay",
            Stdin::Pass => "pass",
        }
    }

    /// The value a store's literal holds, read as one of `StdinWords` by
    /// renki-config's `Choice`, or the refusal naming the words.
    pub fn from_literal<'a, St: Store>(lit: Literal<'a, St>) -> Outcome<Self, BadValue<'a>> {
        read::<Stdin, St>(lit)
    }
}

impl Word for Stdin {
    type Words = StdinWords;

    const VARIANTS: &'static [Self] = &Stdin::ALL;

    fn spelt(self) -> &'static str {
        self.word()
    }
}

impl fmt::Display for Stdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}
