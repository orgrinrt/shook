//! The shelves a document is parsed into are sized from the document, so a
//! text far past what any fixed size would hold still parses.

use notko::Maybe;
use renki_config::Walk;
use shook_schema_testing::{declared, parse_refusal, stack};

/// A declaration of `n` events, each spelled with dotted keys, which the store
/// spells whole into its spelling shelf.
fn dotted(n: usize) -> String {
    let mut text = String::from("front = \"git\"\ndoors = [\"hook\"]\n");
    for at in 0 .. n {
        text.push_str(&format!(
            "events.event-number-{at}.blocks = true\nevents.event-number-{at}.doors = [\"hook\"]\n"
        ));
    }
    text
}

#[test]
fn a_declaration_far_past_a_fixed_shelf_reads_and_walks_every_event() {
    let text = dotted(1500);
    assert!(text.len() > 1 << 16, "the text is {} bytes", text.len());
    declared(&text, |d| {
        let mut walk = d.events();
        let mut seen = 0;
        while let Maybe::Is((name, _)) = walk.step() {
            assert_eq!(name, format!("event-number-{seen}"));
            seen += 1;
        }
        assert_eq!(seen, 1500);
    });
}

#[test]
fn each_file_of_a_manifest_gets_a_shelf_of_its_own_size() {
    let big: String = (0 .. 600)
        .map(|at| format!("[[git.pre-commit]]\nname = \"row-{at}\"\nrun = [\"a\"]\n"))
        .collect();
    let files = [("shook.toml", "name = \"m\"\n"), ("shook.local.toml", big.as_str())];
    stack(&files, |s| assert_eq!(s.layers().len(), 2));
}

#[test]
fn a_text_the_store_refuses_says_why_and_a_text_it_reads_says_nothing() {
    assert_eq!(parse_refusal("a = 1\n"), None);
    let words = parse_refusal("a = \n").expect("refused");
    assert!(words.contains("not a document"), "{words}");
}

#[test]
#[should_panic(expected = "the declaration reads")]
fn a_declaration_that_does_not_read_fails_the_test_that_asked_for_it() {
    declared("front = \"git\"\n", |_| ());
}
