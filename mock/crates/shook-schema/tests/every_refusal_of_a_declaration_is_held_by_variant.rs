//! Every variant of `BadDeclaration` has fixtures that are refused with it, at
//! the key each stands at and with its words, written one row a variant: a
//! variant no row names stops the build.

#[path = "common/git.rs"]
mod git;
#[macro_use]
#[path = "common/held.rs"]
mod held;

use git::GIT;
use notko::Outcome;
use shook_schema::BadDeclaration;
use shook_schema_testing::declaration;

/// `text` with the first `from` put as `to`; `from` must be there.
fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from:?} is in the text");
    text.replacen(from, to, 1)
}

/// The row of the variant, the key and the words of the refusal of `text`.
fn refused(text: &str) -> (&'static str, String, String) {
    declaration(text, |read| {
        match read {
            Outcome::Ok(_) => panic!("the declaration is refused:\n{text}"),
            Outcome::Err(e) => (row_of(&e), e.key().to_owned(), e.to_string()),
        }
    })
}

const POST: &str = "blocks = false\ndoors = [\"hook\"]";
const FRONT: &str = "front = \"git\"\ndoors = [\"hook\"]\n";

/// A fixture: the text, the key and the words.
type Case = (String, &'static str, &'static str);

held! {
    Case, BadDeclaration<'_>,
    BadDeclaration::UnknownKey(_) => [
        (
            format!("colour = 1\n{GIT}"),
            "colour",
            "colour is no key of a front's declaration",
        ),
        (
            "front.x = 1\ndoors = [\"hook\"]\n".into(),
            "front.x",
            "front.x is no key of a front's declaration",
        ),
        (
            "front = \"git\"\ndoors.x = 1\n".into(),
            "doors.x",
            "doors.x is no key of a front's declaration",
        ),
        (
            format!("{GIT}[row.width]\n"),
            "row.width",
            "row.width is no key of a front's declaration",
        ),
        (
            format!("{FRONT}events.a.blocks = true\nevents.a.doors = [\"hook\"]\nevents.a.b.blocks = true\n"),
            "events.a.b.blocks",
            "events.a.b.blocks is no key of a front's declaration",
        ),
    ],
    BadDeclaration::WrongKind(..) => [
        (
            edit(GIT, "blocks = true", "blocks = 1"),
            "events.pre-commit.blocks",
            "events.pre-commit.blocks: an integer is not bool",
        ),
        (
            edit(GIT, "paths = true", "paths = \"yes\""),
            "events.pre-commit.paths",
            "events.pre-commit.paths: \"yes\" is not bool",
        ),
        (
            edit(GIT, "paths = true", "async = 1"),
            "events.pre-commit.async",
            "events.pre-commit.async: an integer is not bool",
        ),
        (
            edit(GIT, "kind = \"bool\"", "kind = 1"),
            "row.answers.kind",
            "row.answers.kind: an integer is not text",
        ),
        (
            edit(GIT, POST, "blocks = false\ndoors = [1]"),
            "events.post-commit.doors",
            "events.post-commit.doors: an integer is not text",
        ),
        (
            edit(GIT, "stdin = \"pass\"", "stdin = 1"),
            "events.pre-push.stdin",
            "events.pre-push.stdin: an integer is not one of none, replay, pass",
        ),
        (
            format!("{FRONT}events = 1\n"),
            "events",
            "events: an integer is not table",
        ),
        (
            format!("{FRONT}events = true\n"),
            "events",
            "events: a boolean is not table",
        ),
        (
            format!("{FRONT}events = \"x\"\n"),
            "events",
            "events: \"x\" is not table",
        ),
        (
            format!("{FRONT}events = [1]\n"),
            "events",
            "events: a list is not table",
        ),
        (
            format!("{FRONT}row = 1\n"),
            "row",
            "row: an integer is not table",
        ),
        (
            format!("{FRONT}row = [\"x\"]\n"),
            "row",
            "row: a list is not table",
        ),
    ],
    BadDeclaration::UnknownKind(..) => [
        (
            edit(GIT, "kind = \"bool\"", "kind = \"float\""),
            "row.answers.kind",
            "row.answers.kind: renki-config has no kind float",
        ),
    ],
    BadDeclaration::Shadows(_) => [
        (
            format!("{GIT}[row.name]\nkind = \"text\"\n"),
            "row.name.kind",
            "row.name.kind is a base key every row has already",
        ),
        (
            format!("{GIT}[row.async]\nkind = \"bool\"\n"),
            "row.async.kind",
            "row.async.kind is a base key every row has already",
        ),
        (
            format!("{GIT}[row.miss]\nkind = \"text\"\n"),
            "row.miss.kind",
            "row.miss.kind is a base key every row has already",
        ),
        (
            format!("{GIT}[row.budget]\nkind = \"int\"\n"),
            "row.budget.kind",
            "row.budget.kind is a base key every row has already",
        ),
    ],
    BadDeclaration::BadName(_) => [
        (
            edit(GIT, "front = \"git\"", "front = \"meta\""),
            "front",
            "front: a name is not empty, holds no dot, and no front is meta or name",
        ),
        (
            edit(GIT, POST, "blocks = false\ndoors = [\"\"]"),
            "events.post-commit.doors",
            "events.post-commit.doors: a name is not empty, holds no dot, and no front is meta \
             or name",
        ),
        (
            edit(GIT, POST, "blocks = false\ndoors = [\"a.b\"]"),
            "events.post-commit.doors",
            "events.post-commit.doors: a name is not empty, holds no dot, and no front is meta \
             or name",
        ),
        (
            format!("{FRONT}events.\"\".blocks = true\n"),
            "events..blocks",
            "events..blocks: a name is not empty, holds no dot, and no front is meta or name",
        ),
        (
            format!("{FRONT}row.\"\".kind = \"bool\"\n"),
            "row..kind",
            "row..kind: a name is not empty, holds no dot, and no front is meta or name",
        ),
    ],
    BadDeclaration::Missing(..) => [
        (
            edit(GIT, "front = \"git\"\n", ""),
            "front",
            "the declaration has no front",
        ),
        (
            edit(GIT, "doors = [\"hook\"]\n", ""),
            "doors",
            "the declaration has no doors",
        ),
        (
            edit(GIT, POST, "blocks = false"),
            "events.post-commit",
            "events.post-commit has no doors; every event says it",
        ),
        (
            format!("{GIT}[events.pre-rebase]\ndoors = [\"hook\"]\n"),
            "events.pre-rebase",
            "events.pre-rebase has no blocks; every event says it",
        ),
    ],
    BadDeclaration::NoDoors(_) => [
        (
            edit(GIT, "doors = [\"hook\"]", "doors = []"),
            "doors",
            "doors names no door",
        ),
        (
            edit(GIT, POST, "blocks = false\ndoors = []"),
            "events.post-commit.doors",
            "events.post-commit.doors names no door",
        ),
    ],
    BadDeclaration::UnknownDoor(..) => [
        (
            edit(GIT, POST, "blocks = false\ndoors = [\"mod\"]"),
            "events.post-commit.doors",
            "events.post-commit.doors: the front declares no door mod",
        ),
    ],
    BadDeclaration::DoorTwice(..) => [
        (
            edit(GIT, "doors = [\"hook\"]", "doors = [\"hook\", \"hook\"]"),
            "doors",
            "doors names the door hook twice",
        ),
        (
            edit(GIT, POST, "blocks = false\ndoors = [\"hook\", \"hook\"]"),
            "events.post-commit.doors",
            "events.post-commit.doors names the door hook twice",
        ),
    ],
}

#[test]
fn every_fixture_is_refused_with_its_variant_its_key_and_words() {
    for (row, (text, key, words)) in fixtures() {
        let (got, at, said) = refused(&text);
        assert_eq!(
            (got, at.as_str(), said.as_str()),
            (row, key, words),
            "{text}"
        );
    }
}

#[test]
fn the_first_refusal_in_the_documents_order_is_the_one_answered() {
    let wrong = edit(GIT, "blocks = true", "blocks = 1");
    let before = format!("colour.x = 1\n{wrong}");
    let after = format!("{wrong}[colour]\nx = 1\n");
    assert_eq!(refused(&before).1, "colour.x");
    assert_eq!(refused(&after).1, "events.pre-commit.blocks");
}

#[test]
fn a_missing_key_is_answered_after_every_key_the_document_holds() {
    let text = format!("colour = 1\n{}", edit(GIT, "front = \"git\"\n", ""));
    assert_eq!(refused(&text).1, "colour");
}
