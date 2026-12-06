//! A `Declaration` is only built by reading a document, which refuses an event
//! it cannot read: its fields are private and it has no other constructor.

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
