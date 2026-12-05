//! A front `claude` whose events differ in whether they block and whether a
//! row on them may run detached, and a row of it read back.

use notko::{Maybe, Outcome};
use renki_config::Walk;
use renki_manifest::Toml;
use shook_schema::{Declaration, Event, Row, Rows};

use crate::declared::declared;
use crate::stack::stack;

/// A front `claude` with the door `settings`: `PreToolUse` blocks and a row on
/// it may run detached; `PermissionRequest` blocks and may not; `Stop` does
/// not block and says it may not; `Notification` does not block and may.
pub const CLAUDE: &str = "front = \"claude\"\ndoors = [\"settings\"]\n\
    [events.PreToolUse]\nblocks = true\ndoors = [\"settings\"]\nasync = true\n\
    [events.PermissionRequest]\nblocks = true\ndoors = [\"settings\"]\n\
    [events.Stop]\nblocks = false\ndoors = [\"settings\"]\nasync = false\n\
    [events.Notification]\nblocks = false\ndoors = [\"settings\"]\nasync = true\n";

/// The first row of `event` of the front `declaration` declares, in the
/// manifest whose one file holds `manifest`, handed to `f` with what the
/// declaration says of its event.
pub fn first_row<R>(
    declaration: &str,
    manifest: &str,
    event: &str,
    f: impl FnOnce(&Row<'_, Toml>, &Event<'_, Toml>) -> R,
) -> R {
    declared(declaration, |d: &Declaration<'_, Toml>| {
        let rule = d.event(event).unwrap();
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

/// What a row's reader answers, where it reads; the refusal's words where not.
pub fn read<T, St: renki_config::Store>(answer: Outcome<T, shook_schema::BadRow<'_, St>>) -> T {
    match answer {
        Outcome::Ok(value) => value,
        Outcome::Err(e) => panic!("the key reads: {e}"),
    }
}
