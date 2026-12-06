//! A struct literal of an `Events` outside the crate is refused: its fields
//! are private. It proves that and no more; which public functions answer an
//! `Events` is a fact of the surface this test does not hold.

use renki_config::Store;
use renki_manifest::Toml;
use shook_schema::{Declaration, Events};

fn built<'a>(
    declaration: Declaration<'a, Toml>,
    keys: <Toml as Store>::Keys<'a>,
) -> Events<'a, Toml> {
    Events {
        declaration,
        keys,
    }
}

fn main() {}
