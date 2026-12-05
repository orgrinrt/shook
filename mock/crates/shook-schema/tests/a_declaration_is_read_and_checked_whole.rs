//! A front's declaration: what it says once read, and every refusal of one,
//! with the key it stands at.

mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/refusal.rs"]
mod refusal;

use declared::{GIT, declared};
use notko::Maybe;
use refusal::refusal;
use renki_config::Walk;
use shook_schema::{Doors, Stdin};

fn names(mut doors: Doors<'_, renki_manifest::Toml>) -> Vec<String> {
    let mut out = Vec::new();
    while let Maybe::Is(door) = doors.step() {
        out.push(door.to_owned());
    }
    out
}

const CLAUDE: &str = "front = \"claude\"\ndoors = [\"settings\", \"mod\"]\n\
    [events.PreToolUse]\nblocks = true\ndoors = [\"settings\", \"mod\"]\nstdin = \"replay\"\n\
    [events.Stop]\nblocks = false\ndoors = [\"mod\"]\n\
    [row.matcher]\nkind = \"text\"\n";

#[test]
fn a_declaration_answers_its_front_its_doors_and_each_event() {
    declared(CLAUDE, |d| {
        assert_eq!(d.front(), "claude");
        assert_eq!(names(d.doors()), ["settings", "mod"]);
        let tool = d.event("PreToolUse").unwrap();
        assert!(tool.blocks());
        assert_eq!(names(tool.doors()), ["settings", "mod"]);
        assert!(!tool.paths());
        assert_eq!(tool.stdin(), Maybe::Is(Stdin::Replay));
        let stop = d.event("Stop").unwrap();
        assert!(!stop.blocks());
        assert_eq!(names(stop.doors()), ["mod"]);
        assert_eq!(stop.stdin(), Maybe::Isnt);
    });
}

#[test]
fn an_event_the_declaration_does_not_name_is_none() {
    declared(CLAUDE, |d| {
        assert!(d.event("PostToolUse").isnt());
        assert!(d.event("Pre").isnt());
    });
}

#[test]
fn paths_is_read_where_an_event_says_it() {
    declared(GIT, |d| {
        assert!(d.event("pre-commit").unwrap().paths());
        assert!(!d.event("pre-push").unwrap().paths());
    });
}

#[test]
fn the_row_keys_are_answered_in_order_with_their_kinds() {
    declared(GIT, |d| {
        assert_eq!(d.row_keys().collect::<Vec<_>>(), ["answers", "colour"]);
        assert_eq!(d.row_key("answers").unwrap().kind(), "bool");
        assert_eq!(d.row_key("colour").unwrap().kind(), "text");
        assert!(d.row_key("matcher").isnt());
    });
}

#[test]
fn a_front_may_be_named_shook() {
    let text = GIT.replacen("front = \"git\"", "front = \"shook\"", 1);
    declared(&text, |d| assert_eq!(d.front(), "shook"));
}

#[test]
fn an_unknown_key_is_refused_where_it_stands() {
    for (text, key) in [
        (format!("colour = 1\n{GIT}"), "colour"),
        (format!("{GIT}width = 1\n"), "row.colour.width"),
        (
            GIT.replace("paths = true", "absent = \"refuse\""),
            "events.pre-commit.absent",
        ),
        (
            format!("{GIT}[row.width]\ndefault = 1\n"),
            "row.width.default",
        ),
        (
            format!("{GIT}[events.pre-commit.more]\nx = 1\n"),
            "events.pre-commit.more.x",
        ),
    ] {
        assert_eq!(refusal(&text).0, key, "{text}");
    }
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_naming_the_kind() {
    let (key, said) = refusal(&GIT.replacen("blocks = true", "blocks = \"yes\"", 1));
    assert_eq!(key, "events.pre-commit.blocks");
    assert!(said.contains("bool"), "{said}");
    let (key, said) = refusal(&GIT.replace("stdin = \"pass\"", "stdin = \"maybe\""));
    assert_eq!(key, "events.pre-push.stdin");
    assert!(said.contains("one of none, replay, pass"), "{said}");
    let (key, _) = refusal(&GIT.replacen("front = \"git\"", "front = 1", 1));
    assert_eq!(key, "front");
    let (key, _) = refusal(&GIT.replacen("doors = [\"hook\"]", "doors = \"hook\"", 1));
    assert_eq!(key, "doors");
    let (key, _) = refusal(&GIT.replacen("doors = [\"hook\"]", "doors = [1]", 1));
    assert_eq!(key, "doors");
}

#[test]
fn a_kind_renki_config_has_not_is_refused() {
    let (key, said) = refusal(&GIT.replace("kind = \"bool\"", "kind = \"float\""));
    assert_eq!(key, "row.answers.kind");
    assert!(said.contains("float"), "{said}");
}

#[test]
fn a_row_key_shadowing_a_base_key_is_refused() {
    for base in ["name", "run", "when", "paths", "stdin"] {
        let (key, _) = refusal(&format!("{GIT}[row.{base}]\nkind = \"text\"\n"));
        assert_eq!(key, format!("row.{base}.kind"));
    }
}

#[test]
fn a_front_outside_the_grammar_is_refused() {
    for front in ["", "a.b", "meta", "name"] {
        let text = GIT.replacen("front = \"git\"", &format!("front = \"{front}\""), 1);
        let (key, said) = refusal(&text);
        assert_eq!(key, "front", "{front}");
        assert!(said.contains("holds no dot"), "{said}");
    }
}

#[test]
fn a_door_outside_the_grammar_is_refused() {
    for door in ["", "a.b"] {
        let text = GIT.replacen("doors = [\"hook\"]", &format!("doors = [\"{door}\"]"), 1);
        assert_eq!(refusal(&text).0, "doors", "{door}");
    }
}

#[test]
fn a_missing_front_or_doors_is_refused() {
    let (key, said) = refusal(&GIT.replacen("front = \"git\"\n", "", 1));
    assert_eq!(
        (key.as_str(), said.as_str()),
        ("front", "the declaration has no front")
    );
    let no_doors = GIT.replacen("doors = [\"hook\"]\n", "", 1);
    let (key, said) = refusal(&no_doors);
    assert_eq!(
        (key.as_str(), said.as_str()),
        ("doors", "the declaration has no doors")
    );
}

#[test]
fn every_event_says_whether_it_blocks() {
    let text = GIT.replacen("blocks = false\n", "", 1);
    let (key, said) = refusal(&text);
    assert_eq!(key, "events.post-commit");
    assert!(said.contains("has no blocks"), "{said}");
}

#[test]
fn every_event_names_its_doors() {
    let text = format!("{GIT}[events.pre-rebase]\nblocks = true\n");
    let (key, said) = refusal(&text);
    assert_eq!(key, "events.pre-rebase");
    assert!(said.contains("has no doors"), "{said}");
}

#[test]
fn an_event_declared_as_an_empty_table_is_refused() {
    let (key, _) = refusal(&format!("{GIT}[events.pre-rebase]\n"));
    assert_eq!(key, "events.pre-rebase");
}

#[test]
fn a_list_of_no_doors_is_refused() {
    let (key, _) = refusal(&GIT.replacen("doors = [\"hook\"]", "doors = []", 1));
    assert_eq!(key, "doors");
    let (key, _) = refusal(&GIT.replace(
        "blocks = false\ndoors = [\"hook\"]",
        "blocks = false\ndoors = []",
    ));
    assert_eq!(key, "events.post-commit.doors");
}

#[test]
fn an_event_s_door_the_front_does_not_declare_is_refused() {
    let text = GIT.replace(
        "blocks = false\ndoors = [\"hook\"]",
        "blocks = false\ndoors = [\"mod\"]",
    );
    let (key, said) = refusal(&text);
    assert_eq!(key, "events.post-commit.doors");
    assert!(said.contains("no door mod"), "{said}");
}

#[test]
fn a_door_named_twice_is_refused() {
    let (key, said) =
        refusal(&GIT.replacen("doors = [\"hook\"]", "doors = [\"hook\", \"hook\"]", 1));
    assert_eq!(key, "doors");
    assert!(said.contains("hook twice"), "{said}");
    let text = GIT.replace(
        "blocks = false\ndoors = [\"hook\"]",
        "blocks = false\ndoors = [\"hook\", \"hook\"]",
    );
    assert_eq!(refusal(&text).0, "events.post-commit.doors");
}

#[test]
fn an_event_door_may_come_before_the_front_s_doors_in_the_file() {
    let text = "front = \"git\"\nevents.post-commit.blocks = false\n\
        events.post-commit.doors = [\"hook\"]\ndoors = [\"hook\"]\n";
    declared(text, |d| assert!(d.event("post-commit").is()));
}

#[test]
fn an_empty_event_or_row_key_name_is_refused_as_a_name() {
    let (key, said) = refusal(&format!(
        "{GIT}[events.\"\"]\nblocks = true\ndoors = [\"hook\"]\n"
    ));
    assert_eq!(key, "events..blocks");
    assert!(said.contains("holds no dot"), "{said}");
    let (key, _) = refusal(&format!("{GIT}[row.\"\"]\nkind = \"text\"\n"));
    assert_eq!(key, "row..kind");
}

#[test]
fn a_dotted_event_or_row_key_name_is_refused_at_the_key_its_spelling_makes() {
    let (key, said) = refusal(&format!(
        "{GIT}[events.\"pre.rebase\"]\nblocks = true\ndoors = [\"hook\"]\n"
    ));
    assert_eq!(key, "events.pre.rebase.blocks");
    assert!(said.contains("no key of a front's declaration"), "{said}");
    let (key, _) = refusal(&format!("{GIT}[row.\"a.b\"]\nkind = \"text\"\n"));
    assert_eq!(key, "row.a.b.kind");
}
