//! The shelves a document is parsed into, which every test that parses a
//! manifest or a declaration in memory takes. The helpers over them are each a
//! file of their own, `stack.rs`, `declared.rs` and `refusal.rs`, which a test
//! takes by `#[path]` where it uses them, so no test carries one it does not.

use tomlfuse_parse::Node;

/// The shelves one document is parsed into.
pub struct Shelf {
    pub nodes:    Vec<Node>,
    pub spelling: Vec<u8>,
}

impl Shelf {
    pub fn new() -> Shelf {
        Shelf {
            nodes:    vec![Node::EMPTY; 1 << 12],
            spelling: vec![0u8; 1 << 14],
        }
    }
}
