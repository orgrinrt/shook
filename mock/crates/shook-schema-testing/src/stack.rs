//! A manifest's layers, parsed from text in memory through renki-manifest's
//! TOML store, with no file and no directory, checked as a stack.

use notko::{Maybe, Outcome};
use renki_config::{Layer, Stack, Store, layer_of};
use renki_manifest::Toml;
use tomlfuse_parse::Node;

use crate::shelf::Shelf;

/// The manifest `shook` whose files, lowest first, are `files`, each a file
/// name and its text, checked as a stack and handed to `f`. The test fails
/// where a file is no TOML document, is no layer of the manifest or the stack
/// does not check.
pub fn stack<R>(files: &[(&str, &str)], f: impl FnOnce(&Stack<'_, Toml>) -> R) -> R {
    let mut shelves: Vec<Shelf> = files
        .iter()
        .map(|(_, text)| Shelf::for_text(text))
        .collect();
    let mut pairs: Vec<(&mut [Node], &mut [u8])> = shelves
        .iter_mut()
        .map(|s| (&mut s.nodes[..], &mut s.spelling[..]))
        .collect();
    let mut slots = Vec::new();
    for ((file, text), pair) in files.iter().zip(pairs.iter_mut()) {
        let doc = match Toml::parse(text, pair) {
            Outcome::Ok(Outcome::Ok(doc)) => doc,
            _ => panic!("{file} parses"),
        };
        let part = match layer_of::<Toml>("shook", file) {
            Outcome::Ok(Maybe::Is(part)) => part,
            _ => panic!("{file} is a part of the manifest shook"),
        };
        slots.push(Maybe::Is(Layer::<Toml>::new(part, file, doc)));
    }
    match Stack::new(&slots) {
        Outcome::Ok(stack) => f(&stack),
        Outcome::Err(e) => panic!("the stack checks: {e}"),
    }
}
