//! `Rows` walks an event's rows layer by layer as the merge hands the list,
//! lowest first, each with the layer it came from and its place there, and
//! `check` answers the first refusal with the layer, the event, the place and
//! the key.

#[path = "common/tree.rs"]
mod tree;

use notko::{Maybe, Outcome};
use renki_config::{Store, Walk};
use renki_manifest::{Manifest, Room, Toml};
use shook_schema::{Declaration, Fault, Rows, check};
use tomlfuse_parse::Node;
use tree::Tree;

/// The manifest `shook.toml` of `tree` read and handed to `f`.
fn read(tree: &Tree, f: impl FnOnce(&Manifest<'_>)) {
    let (mut text, mut spelling, mut nodes, mut path) = (
        vec![0u8; 1 << 16],
        vec![0u8; 1 << 16],
        vec![Node::EMPTY; 1 << 12],
        vec![0u8; 1 << 14],
    );
    let mut layers = vec![Maybe::Isnt; 8];
    let mut room = Room::new(
        &mut text[..],
        &mut spelling[..],
        &mut nodes[..],
        &mut path[..],
        &mut layers[..],
    );
    let base = tree.dir().join("shook.toml");
    match Manifest::find(base.to_str().expect("a path that is text"), &mut room) {
        Outcome::Ok(m) => f(&m),
        Outcome::Err(e) => panic!("the manifest reads: {e}"),
    }
}

const ROW: &str = "[[git.pre-commit]]\nname = \"{}\"\nrun = [\"true\"]\n\n";

fn rows(names: &[&str]) -> String {
    names.iter().map(|n| ROW.replace("{}", n)).collect()
}

#[test]
fn every_row_comes_with_its_layer_and_its_place_there() {
    let tree = Tree::new();
    tree.write(
        "shook.toml",
        &format!("name = \"m\"\n\n{}", rows(&["a", "b"])),
    )
    .write("shook.local.toml", &rows(&["c"]));
    read(&tree, |m| {
        let mut walk = match Rows::new(&m.view(), "git", "pre-commit") {
            Outcome::Ok(rows) => rows,
            Outcome::Err(e) => panic!("the rows walk: {e}"),
        };
        let mut seen = Vec::new();
        while let Maybe::Is(row) = walk.step() {
            let file = row
                .layer()
                .label()
                .rsplit('/')
                .next()
                .unwrap_or("")
                .to_owned();
            let name = match row.name() {
                Outcome::Ok(n) => n.to_owned(),
                Outcome::Err(e) => panic!("a name: {e}"),
            };
            seen.push((file, row.event().to_owned(), row.place(), name));
        }
        let want = [
            ("shook.toml", "pre-commit", 0, "a"),
            ("shook.toml", "pre-commit", 1, "b"),
            ("shook.local.toml", "pre-commit", 0, "c"),
        ]
        .map(|(f, e, p, n)| (f.to_owned(), e.to_owned(), p, n.to_owned()));
        assert_eq!(seen, want);
    });
}

#[test]
fn an_event_no_layer_holds_walks_no_row() {
    let tree = Tree::new();
    tree.write("shook.toml", &format!("name = \"m\"\n\n{}", rows(&["a"])));
    read(&tree, |m| {
        let mut walk = match Rows::new(&m.view(), "git", "pre-push") {
            Outcome::Ok(rows) => rows,
            Outcome::Err(e) => panic!("the rows walk: {e}"),
        };
        assert!(walk.step().isnt());
    });
}

#[test]
fn a_refusal_names_the_layer_the_event_the_place_and_the_key() {
    let tree = Tree::new();
    tree.write("shook.toml", &format!("name = \"m\"\n\n{}", rows(&["a"])))
        .write(
            "shook.local.toml",
            &format!("{}\ncolour = 1\n", rows(&["b"]).trim_end()),
        );
    let text = "front = \"git\"\n[events.pre-commit]\n";
    let mut nodes = vec![Node::EMPTY; 64];
    let mut spelling = vec![0u8; 256];
    let mut shelves = (&mut nodes[..], &mut spelling[..]);
    let doc = match Toml::parse(text, &mut shelves) {
        Outcome::Ok(Outcome::Ok(doc)) => doc,
        _ => panic!("the declaration parses"),
    };
    let declaration = match Declaration::<Toml>::read(doc) {
        Outcome::Ok(d) => d,
        Outcome::Err(e) => panic!("the declaration reads: {e}"),
    };
    read(&tree, |m| {
        let bad = match check(&declaration, &m.view()) {
            Outcome::Err(bad) => bad,
            Outcome::Ok(()) => panic!("an unknown key is refused"),
        };
        assert!(bad.layer().label().ends_with("shook.local.toml"));
        assert_eq!(
            (bad.event(), bad.place(), bad.key(), bad.fault()),
            (
                "pre-commit",
                Maybe::Is(0),
                "git.pre-commit.0.colour",
                Fault::UnknownKey
            )
        );
    });
}
