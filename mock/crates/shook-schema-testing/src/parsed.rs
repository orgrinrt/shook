//! A document parsed through renki-manifest's TOML store, and what the store
//! says where it refuses it.

use notko::Outcome;
use renki_config::Store;
use renki_manifest::Toml;

use crate::shelf::Shelf;

/// The words the store refuses the document `text` with, `None` where it
/// reads.
pub fn parse_refusal(text: &str) -> Option<String> {
    let mut shelf = Shelf::for_text(text);
    let mut pair = (&mut shelf.nodes[..], &mut shelf.spelling[..]);
    match Toml::parse(text, &mut pair) {
        Outcome::Ok(Outcome::Ok(_)) => None,
        Outcome::Ok(Outcome::Err(bad)) => Some(bad.to_string()),
        Outcome::Err(bad) => Some(format!("{bad:?}")),
    }
}
