//! A front's declaration, parsed from text in memory and read.

use notko::Outcome;
use renki_config::Store;
use renki_manifest::Toml;
use shook_schema::{BadDeclaration, Declaration};

use crate::shelf::Shelf;

/// What `Declaration::read` answers for the declaration `text` holds, handed
/// to `f`. The test fails where `text` is no TOML document.
pub fn declaration<R>(
    text: &str,
    f: impl FnOnce(Outcome<Declaration<'_, Toml>, BadDeclaration<'_>>) -> R,
) -> R {
    let mut shelf = Shelf::for_text(text);
    let mut pair = (&mut shelf.nodes[..], &mut shelf.spelling[..]);
    let doc = match Toml::parse(text, &mut pair) {
        Outcome::Ok(Outcome::Ok(doc)) => doc,
        _ => panic!("the declaration parses"),
    };
    f(Declaration::<Toml>::read(doc))
}

/// The declaration `text` holds, which reads, handed to `f`. The test fails
/// with the refusal where it does not read.
pub fn declared<R>(text: &str, f: impl FnOnce(&Declaration<'_, Toml>) -> R) -> R {
    declaration(text, |read| {
        match read {
            Outcome::Ok(d) => f(&d),
            Outcome::Err(e) => panic!("the declaration reads: {e}"),
        }
    })
}

/// The key and the words of the refusal `Declaration::read` answers for the
/// declaration `text`. The test fails where it reads.
pub fn refusal(text: &str) -> (String, String) {
    declaration(text, |read| {
        match read {
            Outcome::Ok(_) => panic!("the declaration is refused:\n{text}"),
            Outcome::Err(e) => (e.key().to_owned(), e.to_string()),
        }
    })
}
