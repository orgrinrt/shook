//! `Declaration::events` walks every event a declaration holds, each once, as
//! its name and what `Declaration::event` answers for it.

#[path = "common/claude.rs"]
mod claude;
#[path = "common/git.rs"]
mod git;

use claude::CLAUDE;
use git::GIT;
use notko::Maybe;
use renki_config::Walk;
use renki_manifest::Toml;
use shook_schema::{Declaration, Event, Stdin};
use shook_schema_testing::{declared, refusal};

/// What an event reads: whether it blocks, its doors, whether it touches
/// paths, the stdin it fixes and whether a row on it may run detached.
type Read = (bool, Vec<String>, bool, Maybe<Stdin>, bool);

fn read(event: &Event<'_, Toml>) -> Read {
    let mut doors = event.doors();
    let mut names = Vec::new();
    while let Maybe::Is(door) = doors.step() {
        names.push(door.to_owned());
    }
    (
        event.blocks(),
        names,
        event.paths(),
        event.stdin(),
        event.may_detach(),
    )
}

/// Every event `d` walks, in the order it walks them.
fn walked(d: &Declaration<'_, Toml>) -> Vec<(String, Read)> {
    let mut walk = d.events();
    let mut seen = Vec::new();
    while let Maybe::Is((name, event)) = walk.step() {
        seen.push((name.to_owned(), read(&event)));
    }
    seen
}

fn names(seen: &[(String, Read)]) -> Vec<&str> {
    seen.iter().map(|(name, _)| name.as_str()).collect()
}

#[test]
fn the_events_are_walked_in_the_order_of_the_tables() {
    declared(GIT, |d| {
        assert_eq!(names(&walked(d)), ["pre-commit", "pre-push", "post-commit"]);
    });
    declared(CLAUDE, |d| {
        assert_eq!(names(&walked(d)), [
            "PreToolUse",
            "PermissionRequest",
            "Stop",
            "Notification"
        ]);
    });
}

#[test]
fn each_event_is_what_the_declaration_answers_for_its_name() {
    for text in [GIT, CLAUDE] {
        declared(text, |d| {
            for (name, got) in walked(d) {
                let one = d.event(&name).expect("the walk names an event it holds");
                assert_eq!(got, read(&one), "{name}");
            }
        });
    }
}

#[test]
fn each_name_the_declaration_answers_is_walked() {
    declared(GIT, |d| {
        let seen = walked(d);
        for name in ["pre-commit", "pre-push", "post-commit", "pre-rebase", "Pre", ""] {
            assert_eq!(d.event(name).is(), names(&seen).contains(&name), "{name:?}");
        }
    });
}

#[test]
fn what_the_walk_reads_of_an_event_is_what_the_declaration_says() {
    declared(GIT, |d| {
        let seen = walked(d);
        let (_, commit) = &seen[0];
        assert_eq!(
            commit,
            &(true, vec!["hook".to_owned()], true, Maybe::Isnt, false)
        );
        let (_, push) = &seen[1];
        assert_eq!(
            push,
            &(
                true,
                vec!["hook".to_owned()],
                false,
                Maybe::Is(Stdin::Pass),
                false
            )
        );
    });
    declared(CLAUDE, |d| {
        let seen = walked(d);
        let detached: Vec<bool> = seen.iter().map(|(_, read)| read.4).collect();
        assert_eq!(detached, [true, false, false, true]);
    });
}

#[test]
fn a_declaration_of_one_event_walks_that_one() {
    let text = "front = \"git\"\ndoors = [\"hook\"]\n\
        [events.pre-commit]\nblocks = true\ndoors = [\"hook\"]\n";
    declared(text, |d| {
        let seen = walked(d);
        assert_eq!(names(&seen), ["pre-commit"]);
    });
}

#[test]
fn a_declaration_of_no_event_walks_none() {
    declared("front = \"git\"\ndoors = [\"hook\"]\n", |d| {
        assert!(walked(d).is_empty());
        assert!(d.events().step().isnt());
    });
}

#[test]
fn a_walk_that_has_ended_stays_ended() {
    declared(GIT, |d| {
        let mut walk = d.events();
        let mut steps = 0;
        while walk.step().is() {
            steps += 1;
        }
        assert_eq!(steps, 3);
        assert!(walk.step().isnt());
        assert!(walk.step().isnt());
    });
}

#[test]
fn a_second_walk_of_the_same_declaration_answers_the_same() {
    declared(CLAUDE, |d| assert_eq!(walked(d), walked(d)));
}

#[test]
fn an_event_spelled_with_dotted_keys_is_walked_once() {
    let one = "front = \"git\"\ndoors = [\"hook\"]\n\
        events.a.blocks = true\nevents.a.doors = [\"hook\"]\n\
        events.b.blocks = false\nevents.b.doors = [\"hook\"]\n";
    let interleaved = "front = \"git\"\ndoors = [\"hook\"]\n\
        events.a.doors = [\"hook\"]\nevents.b.doors = [\"hook\"]\n\
        events.b.blocks = false\nevents.a.blocks = true\n";
    for text in [one, interleaved] {
        declared(text, |d| {
            let seen = walked(d);
            let mut found = names(&seen);
            found.sort_unstable();
            assert_eq!(found, ["a", "b"], "{text}");
            for (name, got) in &seen {
                assert_eq!(got.0, name == "a", "{name}");
            }
        });
    }
}

#[test]
fn an_event_named_blocks_is_walked_once_under_that_name() {
    let alone = "front = \"git\"\ndoors = [\"hook\"]\n\
        [events.blocks]\nblocks = true\ndoors = [\"hook\"]\n";
    let beside = format!("{alone}[events.stop]\nblocks = false\ndoors = [\"hook\"]\n");
    let dotted = "front = \"git\"\ndoors = [\"hook\"]\n\
        events.blocks.blocks = false\nevents.blocks.doors = [\"hook\"]\n";
    for (text, names_walked) in [
        (alone.to_owned(), &["blocks"][..]),
        (beside, &["blocks", "stop"][..]),
        (dotted.to_owned(), &["blocks"][..]),
    ] {
        declared(&text, |d| {
            let seen = walked(d);
            assert_eq!(names(&seen), names_walked, "{text}");
            for (name, got) in &seen {
                let one = d.event(name).expect("the walk names an event it holds");
                assert_eq!(got, &read(&one), "{name}");
            }
        });
    }
}

#[test]
fn an_event_a_read_refuses_is_in_no_declaration_to_walk() {
    for (text, key) in [
        (
            format!("{GIT}[events.pre-rebase]\ndoors = [\"hook\"]\n"),
            "events.pre-rebase",
        ),
        (
            format!("{GIT}[events.pre-rebase]\nblocks = true\n"),
            "events.pre-rebase",
        ),
        (
            format!("{GIT}[events.\"pre.rebase\"]\nblocks = true\ndoors = [\"hook\"]\n"),
            "events.pre.rebase.blocks",
        ),
        (
            format!("{GIT}[events.pre-rebase]\nblocks = true\ndoors = [\"mod\"]\n"),
            "events.pre-rebase.doors",
        ),
        (
            format!("{GIT}[events.pre-rebase]\nblocks = 1\ndoors = [\"hook\"]\n"),
            "events.pre-rebase.blocks",
        ),
    ] {
        assert_eq!(refusal(&text).0, key, "{text}");
    }
}

#[test]
fn the_walk_is_named_by_its_front_when_printed() {
    declared(GIT, |d| {
        assert_eq!(format!("{:?}", d.events()), "Events { front: \"git\", .. }");
    });
}
