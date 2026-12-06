//! Every variant of `BadDeclaration` has a fixture that is refused with it, at
//! the key it stands at and with its words, and the places a variant stands at
//! that no other test reached are refused the same.

#[path = "common/git.rs"]
mod git;

use git::GIT;
use notko::Outcome;
use shook_schema::BadDeclaration;
use shook_schema_testing::declaration;

/// The variant's name. No arm but the variants, so a variant added stops the
/// build here until it has a fixture below.
fn variant(bad: &BadDeclaration<'_>) -> &'static str {
    match bad {
        BadDeclaration::UnknownKey(_) => "UnknownKey",
        BadDeclaration::WrongKind(..) => "WrongKind",
        BadDeclaration::UnknownKind(..) => "UnknownKind",
        BadDeclaration::Shadows(_) => "Shadows",
        BadDeclaration::BadName(_) => "BadName",
        BadDeclaration::Missing(..) => "Missing",
        BadDeclaration::NoDoors(_) => "NoDoors",
        BadDeclaration::UnknownDoor(..) => "UnknownDoor",
        BadDeclaration::DoorTwice(..) => "DoorTwice",
    }
}

const VARIANTS: [&str; 9] = [
    "UnknownKey",
    "WrongKind",
    "UnknownKind",
    "Shadows",
    "BadName",
    "Missing",
    "NoDoors",
    "UnknownDoor",
    "DoorTwice",
];

/// The variant, the key and the words of the refusal of `text`.
fn refused(text: &str) -> (&'static str, String, String) {
    declaration(text, |read| {
        match read {
            Outcome::Ok(_) => panic!("the declaration is refused:\n{text}"),
            Outcome::Err(e) => (variant(&e), e.key().to_owned(), e.to_string()),
        }
    })
}

/// `text` with the first `from` put as `to`; `from` must be there.
fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from:?} is in the text");
    text.replacen(from, to, 1)
}

/// A fixture of each variant: the text, the key and the words.
fn fixtures() -> Vec<(String, &'static str, &'static str, String)> {
    let post = "blocks = false\ndoors = [\"hook\"]";
    vec![
        (
            format!("colour = 1\n{GIT}"),
            "UnknownKey",
            "colour",
            "colour is no key of a front's declaration".into(),
        ),
        (
            edit(GIT, "blocks = true", "blocks = 1"),
            "WrongKind",
            "events.pre-commit.blocks",
            "events.pre-commit.blocks: an integer is not bool".into(),
        ),
        (
            edit(GIT, "kind = \"bool\"", "kind = \"float\""),
            "UnknownKind",
            "row.answers.kind",
            "row.answers.kind: renki-config has no kind float".into(),
        ),
        (
            format!("{GIT}[row.name]\nkind = \"text\"\n"),
            "Shadows",
            "row.name.kind",
            "row.name.kind is a base key every row has already".into(),
        ),
        (
            edit(GIT, "front = \"git\"", "front = \"meta\""),
            "BadName",
            "front",
            "front: a name is not empty, holds no dot, and no front is meta or name".into(),
        ),
        (
            edit(GIT, "front = \"git\"\n", ""),
            "Missing",
            "front",
            "the declaration has no front".into(),
        ),
        (
            edit(GIT, post, "blocks = false"),
            "Missing",
            "events.post-commit",
            "events.post-commit has no doors; every event says it".into(),
        ),
        (
            edit(GIT, "doors = [\"hook\"]", "doors = []"),
            "NoDoors",
            "doors",
            "doors names no door".into(),
        ),
        (
            edit(GIT, post, "blocks = false\ndoors = [\"mod\"]"),
            "UnknownDoor",
            "events.post-commit.doors",
            "events.post-commit.doors: the front declares no door mod".into(),
        ),
        (
            edit(GIT, "doors = [\"hook\"]", "doors = [\"hook\", \"hook\"]"),
            "DoorTwice",
            "doors",
            "doors names the door hook twice".into(),
        ),
    ]
}

#[test]
fn every_variant_has_a_fixture_refused_with_its_key_and_words() {
    let mut held = Vec::new();
    for (text, want, key, words) in fixtures() {
        let (got, at, said) = refused(&text);
        assert_eq!(
            (got, at.as_str(), said.as_str()),
            (want, key, words.as_str())
        );
        held.push(got);
    }
    for name in VARIANTS {
        assert!(held.contains(&name), "{name} has a fixture");
    }
}

/// Places a variant stands at that were left unrefused by a test: the text, the
/// variant and the key.
fn places() -> Vec<(String, &'static str, &'static str)> {
    let doors = |from: &str, to: &str| edit(GIT, from, to);
    vec![
        // a wrong kind of every key of an event, of a row key's `kind`, of a door
        (
            edit(GIT, "paths = true", "paths = \"yes\""),
            "WrongKind",
            "events.pre-commit.paths",
        ),
        (
            edit(GIT, "paths = true", "async = 1"),
            "WrongKind",
            "events.pre-commit.async",
        ),
        (
            edit(GIT, "kind = \"bool\"", "kind = 1"),
            "WrongKind",
            "row.answers.kind",
        ),
        (
            doors(
                "blocks = false\ndoors = [\"hook\"]",
                "blocks = false\ndoors = [1]",
            ),
            "WrongKind",
            "events.post-commit.doors",
        ),
        // every base key a row key may not shadow
        (
            format!("{GIT}[row.async]\nkind = \"bool\"\n"),
            "Shadows",
            "row.async.kind",
        ),
        (
            format!("{GIT}[row.miss]\nkind = \"text\"\n"),
            "Shadows",
            "row.miss.kind",
        ),
        (
            format!("{GIT}[row.budget]\nkind = \"int\"\n"),
            "Shadows",
            "row.budget.kind",
        ),
        // a door outside the grammar in an event's own list
        (
            doors(
                "blocks = false\ndoors = [\"hook\"]",
                "blocks = false\ndoors = [\"\"]",
            ),
            "BadName",
            "events.post-commit.doors",
        ),
        (
            doors(
                "blocks = false\ndoors = [\"hook\"]",
                "blocks = false\ndoors = [\"a.b\"]",
            ),
            "BadName",
            "events.post-commit.doors",
        ),
        // a scalar where a table stands
        (
            "front = \"git\"\ndoors = [\"hook\"]\nrow = 1\n".into(),
            "BadName",
            "row",
        ),
        (
            "front = \"git\"\ndoors = [\"hook\"]\nevents = 1\n".into(),
            "BadName",
            "events",
        ),
        (
            "front.x = 1\ndoors = [\"hook\"]\n".into(),
            "UnknownKey",
            "front.x",
        ),
        (
            "front = \"git\"\ndoors.x = 1\n".into(),
            "UnknownKey",
            "doors.x",
        ),
        // a row key with no `kind`
        (format!("{GIT}[row.width]\n"), "UnknownKey", "row.width"),
        // an event's stdin that is no word
        (
            edit(GIT, "stdin = \"pass\"", "stdin = 1"),
            "WrongKind",
            "events.pre-push.stdin",
        ),
    ]
}

#[test]
fn the_places_no_other_test_reached_are_refused_with_their_variant_and_key() {
    for (text, want, key) in places() {
        let (got, at, _) = refused(&text);
        assert_eq!((got, at.as_str()), (want, key), "{text}");
    }
}

#[test]
fn the_first_refusal_in_the_documents_order_is_the_one_answered() {
    let late = format!("{GIT}colour = 1\n");
    assert_eq!(refused(&late).1, "row.colour.colour");
    let wrong = edit(GIT, "blocks = true", "blocks = 1");
    let early = format!("colour = 1\n{wrong}");
    assert_eq!(refused(&early).1, "colour");
    let order = format!("{wrong}colour = 1\n");
    assert_eq!(refused(&order).1, "events.pre-commit.blocks");
}

#[test]
fn a_missing_key_is_answered_after_every_key_the_document_holds() {
    let text = format!("colour = 1\n{}", edit(GIT, "front = \"git\"\n", ""));
    let (got, at, _) = refused(&text);
    assert_eq!((got, at.as_str()), ("UnknownKey", "colour"));
}
