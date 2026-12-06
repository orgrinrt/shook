//! The shelves a document is parsed into, sized by what the parser says it
//! needs.

use notko::Outcome;
use renki_config::{Store, StoreShelf};
use renki_manifest::Toml;
use tomlfuse_parse::{Node, nodes_for};

/// The two shelves one document is parsed into: the index of nodes and the
/// spelling bytes.
pub(crate) struct Shelf {
    pub(crate) nodes:    Vec<Node>,
    pub(crate) spelling: Vec<u8>,
}

impl Shelf {
    /// The shelves a parse of `text` fits in. The index is `nodes_for` of the
    /// text's length, which is always enough; the spelling is what the store
    /// says it needed where a parse over none was refused as short.
    pub(crate) fn for_text(text: &str) -> Shelf {
        let mut nodes = vec![Node::EMPTY; nodes_for(text.len())];
        let wanted = match Toml::parse(text, &mut (&mut nodes[..], &mut [0u8; 0][..])) {
            Outcome::Err(short) if short.shelf() == StoreShelf::Spelling => {
                short.exhausted().wanted
            },
            _ => 0,
        };
        Shelf {
            nodes,
            spelling: vec![0u8; wanted],
        }
    }
}
