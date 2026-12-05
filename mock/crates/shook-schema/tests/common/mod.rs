//! A manifest's layers and a front's declaration, parsed from text in memory
//! through renki-manifest's TOML store, with no file and no directory.

#![allow(dead_code)]

use notko::{Maybe, Outcome};
use renki_config::{Layer, Stack, Store, layer_of};
use renki_manifest::Toml;
use shook_schema::{BadDeclaration, Declaration};
use tomlfuse_parse::Node;

/// The shelves one document is parsed into.
struct Shelf {
    nodes:    Vec<Node>,
    spelling: Vec<u8>,
}

impl Shelf {
    fn new() -> Shelf {
        Shelf {
            nodes:    vec![Node::EMPTY; 1 << 12],
            spelling: vec![0u8; 1 << 14],
        }
    }
}

/// The manifest `shook` whose files, lowest first, are `files`, each a file
/// name and its text, checked as a stack and handed to `f`.
pub fn stack<R>(files: &[(&str, &str)], f: impl FnOnce(&Stack<'_, Toml>) -> R) -> R {
    let mut shelves: Vec<Shelf> = files.iter().map(|_| Shelf::new()).collect();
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

/// The declaration `text` holds, read, handed to `f`.
pub fn declaration<R>(
    text: &str,
    f: impl FnOnce(Outcome<Declaration<'_, Toml>, BadDeclaration<'_>>) -> R,
) -> R {
    let mut shelf = Shelf::new();
    let mut pair = (&mut shelf.nodes[..], &mut shelf.spelling[..]);
    let doc = match Toml::parse(text, &mut pair) {
        Outcome::Ok(Outcome::Ok(doc)) => doc,
        _ => panic!("the declaration parses"),
    };
    f(Declaration::<Toml>::read(doc))
}

/// The declaration `text` holds, which reads, handed to `f`.
pub fn declared<R>(text: &str, f: impl FnOnce(&Declaration<'_, Toml>) -> R) -> R {
    declaration(text, |read| {
        match read {
            Outcome::Ok(d) => f(&d),
            Outcome::Err(e) => panic!("the declaration reads: {e}"),
        }
    })
}

/// The refusal of the declaration `text`, its key and its words.
pub fn refusal(text: &str) -> (String, String) {
    declaration(text, |read| {
        match read {
            Outcome::Ok(_) => panic!("the declaration is refused:\n{text}"),
            Outcome::Err(e) => (e.key().to_owned(), e.to_string()),
        }
    })
}

/// A front `git` with the door `hook`, its event `pre-commit` blocking and
/// touching paths, `pre-push` blocking with its stdin fixed as `pass`,
/// `post-commit` not blocking, and the row keys `answers`, a `bool`, and
/// `colour`, a `text`.
pub const GIT: &str = "front = \"git\"\ndoors = [\"hook\"]\n\
    [events.pre-commit]\nblocks = true\ndoors = [\"hook\"]\npaths = true\n\
    [events.pre-push]\nblocks = true\ndoors = [\"hook\"]\nstdin = \"pass\"\n\
    [events.post-commit]\nblocks = false\ndoors = [\"hook\"]\n\
    [row.answers]\nkind = \"bool\"\n\
    [row.colour]\nkind = \"text\"\n";
