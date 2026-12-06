//! How long a row may run before it counts as a miss.

use core::fmt;
use core::num::NonZeroU32;
use core::time::Duration;

use notko::Outcome;
use renki_config::{BadValue, Got, Int, Kind, Literal, Store};

/// A row's budget, in whole seconds, at least one. Its one field is private and
/// it is built only by reading a literal, so a `Budget` of no time, or of less
/// than none, does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Budget {
    secs: NonZeroU32,
}

impl Budget {
    /// What a budget is, in the words a refusal names it with.
    pub const fn name() -> &'static str {
        "a whole number of seconds above 0"
    }

    /// The budget a store's literal holds, a whole number of seconds above 0
    /// that a `u32` holds, read through renki-config's `Int`, or the refusal
    /// naming what a budget is. It is the only way a `Budget` is built.
    pub fn from_literal<'a, St: Store>(lit: Literal<'a, St>) -> Outcome<Self, BadValue<'a>> {
        let whole = match Int::from_literal::<St>(lit) {
            Outcome::Ok(whole) => whole,
            Outcome::Err(bad) => return Outcome::Err(BadValue::new(Budget::name(), bad.got())),
        };
        match u32::try_from(whole).ok().and_then(NonZeroU32::new) {
            Some(secs) => {
                Outcome::Ok(Budget {
                    secs,
                })
            },
            None => Outcome::Err(BadValue::new(Budget::name(), Got::Int)),
        }
    }

    /// The seconds it holds.
    pub const fn secs(self) -> NonZeroU32 {
        self.secs
    }

    /// The time it holds.
    pub const fn duration(self) -> Duration {
        Duration::from_secs(self.secs.get() as u64)
    }
}

impl fmt::Display for Budget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s", self.secs)
    }
}
