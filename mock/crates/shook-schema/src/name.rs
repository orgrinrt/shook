//! The manifest's own name.

use notko::{Maybe, Outcome};
use renki_config::{BadValue, Got, Kind, Stack, Store, Text, Value, stacked};

use crate::row::is_name;
use crate::{BadRow, Fault};

/// The manifest's `name` over `stack`, as the merge leaves it: text, not
/// empty and holding no `/`, since it prefixes its rows' full names. A stack
/// holding no layer has no manifest and answers `Isnt`; a stack whose layers
/// hold no `name` is refused at its lowest layer.
pub fn manifest_name<'a, St: Store>(
    stack: &Stack<'a, St>,
) -> Outcome<Maybe<&'a str>, BadRow<'a, St>> {
    let mut held = stack.layers().iter().filter_map(|slot| {
        match slot {
            Maybe::Is(layer) => Some(layer),
            Maybe::Isnt => None,
        }
    });
    let Some(lowest) = held.next() else {
        return Outcome::Ok(Maybe::Isnt);
    };
    let refuse = |layer, fault| Outcome::Err(BadRow::new(layer, "", Maybe::Isnt, "name", fault));
    match stacked(stack, "name") {
        Outcome::Ok(Maybe::Is((layer, Value::Stored(lit)))) => {
            match Text::from_literal::<St>(lit) {
                Outcome::Ok(name) if is_name(name) => Outcome::Ok(Maybe::Is(name)),
                Outcome::Ok(_) => refuse(layer, Fault::BadName),
                Outcome::Err(bad) => refuse(layer, Fault::WrongKind(bad)),
            }
        },
        Outcome::Ok(Maybe::Is((layer, _))) => {
            refuse(
                layer,
                Fault::WrongKind(BadValue::new(Text::NAME, Got::List)),
            )
        },
        Outcome::Ok(Maybe::Isnt) => refuse(lowest, Fault::Unnamed),
        // `Stack::new` asked `stacked` this key of every layer holding it, so a
        // checked stack has refused this already; it is answered as no name.
        Outcome::Err(bad) => refuse(bad.layer(), Fault::Unnamed),
    }
}
