//! The shelves a document is parsed into, sized by the store that reads it.

use renki_manifest::Toml;
use tomlfuse_parse::Node;

/// The two shelves one document is parsed into: the index of nodes and the
/// spelling bytes.
pub(crate) struct Shelf {
    pub(crate) nodes:    Vec<Node>,
    pub(crate) spelling: Vec<u8>,
}

impl Shelf {
    /// The shelves a parse of `text` fits in, as the store sizes them. A text
    /// it refuses gets no spelling shelf, so the parse that follows says why.
    pub(crate) fn for_text(text: &str) -> Shelf {
        let mut nodes = vec![Node::EMPTY; Toml::nodes_for(text.len())];
        let wanted = Toml::spelling_for(text, &mut nodes).unwrap_or(0);
        Shelf {
            nodes,
            spelling: vec![0u8; wanted],
        }
    }
}
