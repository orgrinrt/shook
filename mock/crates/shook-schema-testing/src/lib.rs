//! What a test of a front takes of `shook-schema`.
//!
//! A declaration or a manifest parsed from text in memory through
//! renki-manifest's TOML store, a declaration read, a manifest checked against
//! it, and a refusal as its key and its words. It reads no file and runs
//! nothing. The shelves the parser writes into are lent from the heap, sized by
//! what the parser says it needs.

#![forbid(unsafe_code)]

mod checked;
mod declared;
mod parsed;
mod shelf;
mod stack;

pub use checked::{checked, first_row, read};
pub use declared::{declaration, declared, refusal};
pub use parsed::parse_refusal;
pub use stack::stack;
