//! A manifest checked against a front's declaration, and a row of it read
//! back, both parsed from text in memory.

use notko::{Maybe, Outcome};
use renki_config::{Store, Walk};
use renki_manifest::Toml;
use shook_schema::{BadRow, Declaration, Event, Row, Rows, check};

use crate::declared::declared;
use crate::stack::stack;

/// What `check` answers for the manifest whose one file `shook.toml` holds
/// `manifest`, against the declaration `declaration` holds: `None` where it
/// passes, else the refusal's key, its fault as its debug words and the
/// refusal's words.
pub fn checked(declaration: &str, manifest: &str) -> Option<(String, String, String)> {
    declared(declaration, |d| {
        stack(&[("shook.toml", manifest)], |s| {
            match check(d, s) {
                Outcome::Ok(()) => None,
                Outcome::Err(bad) => {
                    Some((
                        bad.key().to_owned(),
                        format!("{:?}", bad.fault()),
                        bad.to_string(),
                    ))
                },
            }
        })
    })
}

/// The first row of `event` of the front `declaration` declares, in the
/// manifest whose one file `shook.toml` holds `manifest`, handed to `f` with
/// what the declaration says of its event. The test fails where the
/// declaration does not name the event, the rows do not walk or the event has
/// no row.
pub fn first_row<R>(
    declaration: &str,
    manifest: &str,
    event: &str,
    f: impl FnOnce(&Row<'_, Toml>, &Event<'_, Toml>) -> R,
) -> R {
    declared(declaration, |d: &Declaration<'_, Toml>| {
        let Maybe::Is(rule) = d.event(event) else {
            panic!("the declaration names {event}");
        };
        stack(&[("shook.toml", manifest)], |s| {
            let mut rows = match Rows::new(s, d.front(), event) {
                Outcome::Ok(rows) => rows,
                Outcome::Err(e) => panic!("the rows walk: {e}"),
            };
            match rows.step() {
                Maybe::Is(row) => f(&row, &rule),
                Maybe::Isnt => panic!("{event} has a row"),
            }
        })
    })
}

/// What a row's reader answered where it reads. The test fails with the
/// refusal's words where it does not.
pub fn read<T, St: Store>(answer: Outcome<T, BadRow<'_, St>>) -> T {
    match answer {
        Outcome::Ok(value) => value,
        Outcome::Err(e) => panic!("the key reads: {e}"),
    }
}
