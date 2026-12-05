//! `Unchecked` names each top-level table that no front handed in covers,
//! once, where the layers first hold it, lowest first.

mod common;
#[path = "common/stack.rs"]
mod stack;

use notko::Maybe;
use renki_config::Walk;
use shook_schema::Unchecked;
use stack::stack;

fn unchecked(files: &[(&str, &str)], covered: &[&str]) -> Vec<(String, String)> {
    stack(files, |s| {
        let mut walk = Unchecked::new(s, |front: &str| covered.contains(&front));
        let mut seen = Vec::new();
        while let Maybe::Is((layer, key)) = walk.step() {
            seen.push((layer.label().to_owned(), key.to_owned()));
        }
        seen
    })
}

const BASE: &str = "name = \"m\"\nmeta.when = \"ci\"\n\
    [[git.pre-commit]]\nname = \"a\"\nrun = [\"a\"]\n\
    [[gti.pre-commit]]\nname = \"b\"\nrun = [\"b\"]\n\
    [[gti.pre-push]]\nname = \"c\"\nrun = [\"c\"]\n";

#[test]
fn a_table_no_front_covers_is_named_once_at_its_first_key() {
    let seen = unchecked(&[("shook.toml", BASE)], &["git"]);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].0, "shook.toml");
    assert!(seen[0].1.starts_with("gti"), "{seen:?}");
}

#[test]
fn meta_and_name_are_never_named() {
    let seen = unchecked(&[("shook.toml", BASE)], &["git", "gti"]);
    assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn a_table_named_shook_is_named_like_any_other() {
    let text = format!("{BASE}[shook]\ntimeout = 1\n");
    let seen = unchecked(&[("shook.toml", &text)], &["git", "gti"]);
    assert_eq!(seen, [(
        "shook.toml".to_owned(),
        "shook.timeout".to_owned()
    )]);
}

#[test]
fn a_table_a_lower_layer_holds_is_not_named_again_above() {
    let local = "[[gti.pre-commit]]\nname = \"d\"\nrun = [\"d\"]\n[[claude.Stop]]\nname = \"e\"\nrun = [\"e\"]\n";
    let seen = unchecked(&[("shook.toml", BASE), ("shook.local.toml", local)], &[
        "git",
    ]);
    let tops: Vec<(String, String)> = seen
        .into_iter()
        .map(|(file, key)| (file, key.split('.').next().unwrap_or("").to_owned()))
        .collect();
    assert_eq!(tops, [
        ("shook.toml".to_owned(), "gti".to_owned()),
        ("shook.local.toml".to_owned(), "claude".to_owned()),
    ]);
}
