//! The two closed words a row and a declaration read: what a row's stdin is,
//! and what an event does where its front cannot run.

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{BadValue, Got, Literal, Store};

/// What a row reads on its stdin: `none`, `/dev/null`; `replay`, its own copy
/// of the event's stdin, read once; `pass`, the event's stdin as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stdin {
    /// Every row reads `/dev/null`.
    None,
    /// The event's stdin is read once and every row reads its own copy.
    Replay,
    /// Rows inherit the event's stdin as it is.
    Pass,
}

impl Stdin {
    /// The word as a manifest or a call spells it.
    pub fn from_word(word: &str) -> Maybe<Self> {
        match word {
            "none" => Maybe::Is(Stdin::None),
            "replay" => Maybe::Is(Stdin::Replay),
            "pass" => Maybe::Is(Stdin::Pass),
            _ => Maybe::Isnt,
        }
    }

    /// The word, as a manifest spells it.
    pub const fn word(self) -> &'static str {
        match self {
            Stdin::None => "none",
            Stdin::Replay => "replay",
            Stdin::Pass => "pass",
        }
    }

    /// The value a store's literal holds, or the refusal naming the kind.
    pub fn from_literal<'a, St: Store>(lit: Literal<'a, St>) -> Outcome<Self, BadValue<'a>> {
        word_of(lit, "one of none, replay, pass", Self::from_word)
    }
}

impl fmt::Display for Stdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// What an event does where its front cannot run on the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absent {
    /// The event passes.
    Pass,
    /// The event is refused.
    Refuse,
}

impl Absent {
    /// The word as a declaration spells it.
    pub fn from_word(word: &str) -> Maybe<Self> {
        match word {
            "pass" => Maybe::Is(Absent::Pass),
            "refuse" => Maybe::Is(Absent::Refuse),
            _ => Maybe::Isnt,
        }
    }

    /// The word, as a declaration spells it.
    pub const fn word(self) -> &'static str {
        match self {
            Absent::Pass => "pass",
            Absent::Refuse => "refuse",
        }
    }

    /// The value a store's literal holds, or the refusal naming the kind.
    pub fn from_literal<'a, St: Store>(lit: Literal<'a, St>) -> Outcome<Self, BadValue<'a>> {
        word_of(lit, "one of pass, refuse", Self::from_word)
    }
}

impl fmt::Display for Absent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// A closed word out of a literal, by `read`, else refused as `kind`.
fn word_of<'a, St: Store, W>(
    lit: Literal<'a, St>,
    kind: &'static str,
    read: impl Fn(&str) -> Maybe<W>,
) -> Outcome<W, BadValue<'a>> {
    let got = match lit {
        Literal::Str(s) => {
            match read(s) {
                Maybe::Is(w) => return Outcome::Ok(w),
                Maybe::Isnt => Got::Text(s),
            }
        },
        Literal::Bool(_) => Got::Bool,
        Literal::Int(_) => Got::Int,
        Literal::List(_) => Got::List,
    };
    Outcome::Err(BadValue::new(kind, got))
}
