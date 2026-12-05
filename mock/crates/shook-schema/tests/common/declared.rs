//! A front's declaration, parsed from text in memory through renki-manifest's
//! TOML store, and the front `git` most tests declare.

use notko::Outcome;
use renki_config::Store;
use renki_manifest::Toml;
use shook_schema::{BadDeclaration, Declaration};

use crate::common::Shelf;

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
