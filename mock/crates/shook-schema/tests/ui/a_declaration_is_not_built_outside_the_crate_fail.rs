//! A struct literal of a `Declaration` outside the crate is refused: its
//! fields are private. It proves that and no more.

use renki_config::Store;
use renki_manifest::Toml;
use shook_schema::Declaration;

fn built<'a>(
    doc: <Toml as Store>::Document<'a>,
    doors: <Toml as Store>::List<'a>,
) -> Declaration<'a, Toml> {
    Declaration {
        doc,
        front: "git",
        doors,
    }
}

fn main() {}
