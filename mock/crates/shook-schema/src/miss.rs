//! What a crash or a time-out of a row answers to a blocking event.

use core::fmt;

use notko::Outcome;
use renki_config::{BadValue, Literal, Store, choices};

use crate::word::{Word, read};

choices!(MissWords = "refuse" | "allow");

/// What a miss of a row answers, its crash or its time-out, on an event that
/// blocks: `refuse`, the event is stopped; `allow`, it goes ahead. A row that
/// says nothing refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    /// The event is stopped.
    Refuse,
    /// The event goes ahead.
    Allow,
}

impl Miss {
    /// Every variant, in the order `MissWords` names their words.
    pub const ALL: [Miss; 2] = [Miss::Refuse, Miss::Allow];

    /// The word, as a manifest spells it.
    pub const fn word(self) -> &'static str {
        match self {
            Miss::Refuse => "refuse",
            Miss::Allow => "allow",
        }
    }

    /// The value a store's literal holds, read as one of `MissWords` by
    /// renki-config's `Choice`, or the refusal naming the words.
    pub fn from_literal<'a, St: Store>(lit: Literal<'a, St>) -> Outcome<Self, BadValue<'a>> {
        read::<Miss, St>(lit)
    }
}

impl Word for Miss {
    type Words = MissWords;

    const VARIANTS: &'static [Self] = &Miss::ALL;

    fn spelt(self) -> &'static str {
        self.word()
    }
}

impl fmt::Display for Miss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}
