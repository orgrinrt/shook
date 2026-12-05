//! The refusal of a front's declaration, as its key and its words.

use notko::Outcome;

use crate::declared::declaration;

/// The refusal of the declaration `text`, its key and its words.
pub fn refusal(text: &str) -> (String, String) {
    declaration(text, |read| {
        match read {
            Outcome::Ok(_) => panic!("the declaration is refused:\n{text}"),
            Outcome::Err(e) => (e.key().to_owned(), e.to_string()),
        }
    })
}
