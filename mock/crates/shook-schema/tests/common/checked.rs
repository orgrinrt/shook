//! What `check` answers for a manifest against a front's declaration, both
//! parsed from text in memory.

use notko::Outcome;
use shook_schema::check;

use crate::declared::declared;
use crate::stack::stack;

/// What `check` answers for the manifest whose one file holds `manifest`
/// against the declaration `declaration`: `None` where it passes, else the
/// refusal's key, its fault as its debug words and the refusal's words.
pub fn checked(declaration: &str, manifest: &str) -> Option<(String, String, String)> {
    declared(declaration, |d| {
        stack(&[("shook.toml", manifest)], |s| {
            match check(d, s) {
                Outcome::Ok(()) => None,
                Outcome::Err(bad) => {
                    Some((
                        bad.key().to_owned(),
                        format!("{:?}", bad.fault()),
                        bad.to_string(),
                    ))
                },
            }
        })
    })
}
