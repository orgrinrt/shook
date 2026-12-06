//! The walk of a declaration's events is only handed out by the declaration:
//! its fields are private and it has no constructor, so no walk starts at a
//! document nothing read.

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
