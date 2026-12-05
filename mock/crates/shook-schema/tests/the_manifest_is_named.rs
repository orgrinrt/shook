//! `manifest_name` reads the manifest's own `name` as the merge leaves it and
//! holds it to the grammar a full name needs.

mod common;
#[path = "common/stack.rs"]
mod stack;

use notko::{Maybe, Outcome};
use shook_schema::manifest_name;
use stack::stack;

/// The name, or the refusal's file, key and fault.
fn named(files: &[(&str, &str)]) -> Result<Maybe<String>, (String, String, String)> {
    stack(files, |s| {
        match manifest_name(s) {
            Outcome::Ok(name) => Ok(name.map(str::to_owned)),
            Outcome::Err(bad) => {
                Err((
                    bad.layer().label().to_owned(),
                    bad.key().to_owned(),
                    format!("{:?}", bad.fault()),
                ))
            },
        }
    })
}

#[test]
fn the_manifest_s_name_is_read() {
    assert_eq!(
        named(&[("shook.toml", "name = \"m\"\n")]),
        Ok(Maybe::Is("m".to_owned()))
    );
}

#[test]
fn a_higher_layer_s_name_wins() {
    let files = [("shook.toml", "name = \"m\"\n"), ("shook.local.toml", "name = \"n\"\n")];
    assert_eq!(named(&files), Ok(Maybe::Is("n".to_owned())));
}

#[test]
fn a_manifest_with_no_name_is_refused_at_its_lowest_layer() {
    let files = [("shook.toml", "x = 1\n"), ("shook.local.toml", "y = 1\n")];
    let refused = named(&files).unwrap_err();
    assert_eq!(
        refused,
        (
            "shook.toml".to_owned(),
            "name".to_owned(),
            "Unnamed".to_owned()
        )
    );
}

#[test]
fn a_name_outside_the_grammar_is_refused_where_it_stands() {
    for name in ["", "m/n"] {
        let base = format!("name = \"{name}\"\n");
        let refused = named(&[("shook.toml", &base)]).unwrap_err();
        assert_eq!(
            refused,
            (
                "shook.toml".to_owned(),
                "name".to_owned(),
                "BadName".to_owned()
            )
        );
    }
}

#[test]
fn a_name_of_the_wrong_kind_is_refused() {
    let refused = named(&[("shook.toml", "name = 1\n")]).unwrap_err();
    assert!(refused.2.starts_with("WrongKind"), "{refused:?}");
    let refused = named(&[("shook.toml", "name = [\"m\"]\n")]).unwrap_err();
    assert!(refused.2.starts_with("WrongKind"), "{refused:?}");
}

#[test]
fn a_stack_of_no_layer_has_no_name() {
    assert_eq!(named(&[]), Ok(Maybe::Isnt));
}
