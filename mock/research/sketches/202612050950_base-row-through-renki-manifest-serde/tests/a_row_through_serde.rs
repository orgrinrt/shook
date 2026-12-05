//! Attempts 1 and 2: the base keys read, and a key a front declares refused.

use notko::Maybe;
use sketch_base_row_through_renki_manifest_serde::{Manifest, read_in};
use tomlfuse_parse::Node;

fn with<R>(text: &str, f: impl FnOnce(Result<Manifest<'_>, String>) -> R) -> R {
    let mut nodes = vec![Node::EMPTY; 256];
    let mut spelling = vec![0u8; 1024];
    let mut shelves = (&mut nodes[..], &mut spelling[..]);
    let mut slots = [Maybe::Isnt];
    let got = read_in::<Manifest<'_>>(text, &mut shelves, &mut slots).map_err(|e| e.to_string());
    f(got)
}

#[test]
fn the_base_keys_of_a_row_read_into_a_derived_type() {
    let text = "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\nwhen = \"ci\"\n";
    with(text, |got| {
        let m = got.expect("the base keys read");
        assert_eq!(m.name, "m");
        assert_eq!(m.git.pre_commit.len, 1);
        let row = m.git.pre_commit.rows[0].as_ref().expect("one row");
        assert_eq!((row.name, row.run.len, row.when), ("fmt", 2, Some("ci")));
    });
}

#[test]
fn a_key_the_front_declares_is_refused_by_the_derived_row() {
    let text =
        "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\"]\nmatcher = \"Bash\"\n";
    with(text, |got| {
        let e = got.expect_err("a front's key is no field of the base row");
        eprintln!("refused: {e}");
        assert!(e.contains("matcher"), "{e}");
    });
}

#[test]
fn a_front_the_type_does_not_name_is_refused() {
    let text = "name = \"m\"\n[[claude.PreToolUse]]\nname = \"guard\"\nrun = [\"guard\"]\n";
    with(text, |got| {
        let e = got.expect_err("a front table the type does not name");
        eprintln!("refused: {e}");
        assert!(e.contains("claude"), "{e}");
    });
}

#[test]
fn the_control_with_no_deny_a_front_s_key_reads_unchecked() {
    use sketch_base_row_through_renki_manifest_serde::UncheckedManifest;
    let text = "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\"]\nmatcher = 1\n";
    let mut nodes = vec![Node::EMPTY; 256];
    let mut spelling = vec![0u8; 1024];
    let mut shelves = (&mut nodes[..], &mut spelling[..]);
    let mut slots = [Maybe::Isnt];
    let got =
        read_in::<UncheckedManifest<'_>>(text, &mut shelves, &mut slots).map_err(|e| e.to_string());
    // `matcher = 1` would be refused by a kind of text a front declared; the
    // derive with no `deny_unknown_fields` reads past it with no word.
    let m = got.expect("the row reads, its unknown key unread");
    assert_eq!(m.git.pre_commit[0].name, "fmt");
}
