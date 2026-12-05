//! `Rows` walks an event's rows layer by layer as the merge hands the list,
//! lowest first, each with the layer it came from and its place there, and a
//! row answers its base keys.

mod common;
#[path = "common/stack.rs"]
mod stack;

use notko::{Maybe, Outcome};
use renki_config::Walk;
use shook_schema::{Row, Rows, Stdin};
use stack::stack;

const ROW: &str = "[[git.pre-commit]]\nname = \"{}\"\nrun = [\"true\"]\n\n";

fn rows(names: &[&str]) -> String {
    names.iter().map(|n| ROW.replace("{}", n)).collect()
}

fn walk(files: &[(&str, &str)], event: &str) -> Vec<(String, String, usize, String)> {
    stack(files, |s| {
        let mut walk = match Rows::new(s, "git", event) {
            Outcome::Ok(rows) => rows,
            Outcome::Err(e) => panic!("the rows walk: {e}"),
        };
        let mut seen = Vec::new();
        while let Maybe::Is(row) = walk.step() {
            let name = match row.name() {
                Outcome::Ok(n) => n.to_owned(),
                Outcome::Err(e) => panic!("a name: {e}"),
            };
            seen.push((
                row.layer().label().to_owned(),
                row.event().to_owned(),
                row.place(),
                name,
            ));
        }
        seen
    })
}

fn want(rows: &[(&str, &str, usize, &str)]) -> Vec<(String, String, usize, String)> {
    rows.iter()
        .map(|(f, e, p, n)| ((*f).to_owned(), (*e).to_owned(), *p, (*n).to_owned()))
        .collect()
}

#[test]
fn every_row_comes_with_its_layer_and_its_place_there() {
    let base = format!("name = \"m\"\n\n{}", rows(&["a", "b"]));
    let local = rows(&["c"]);
    let seen = walk(
        &[("shook.toml", &base), ("shook.local.toml", &local)],
        "pre-commit",
    );
    assert_eq!(
        seen,
        want(&[
            ("shook.toml", "pre-commit", 0, "a"),
            ("shook.toml", "pre-commit", 1, "b"),
            ("shook.local.toml", "pre-commit", 0, "c"),
        ])
    );
}

#[test]
fn a_replace_takes_the_event_s_rows_over_whole() {
    let base = format!("name = \"m\"\n\n{}", rows(&["a", "b"]));
    let local = format!("meta.replace = [\"git.pre-commit\"]\n\n{}", rows(&["c"]));
    let seen = walk(
        &[("shook.toml", &base), ("shook.local.toml", &local)],
        "pre-commit",
    );
    assert_eq!(seen, want(&[("shook.local.toml", "pre-commit", 0, "c")]));
}

#[test]
fn an_event_no_layer_holds_walks_no_row() {
    let base = format!("name = \"m\"\n\n{}", rows(&["a"]));
    assert!(walk(&[("shook.toml", &base)], "pre-push").is_empty());
}

#[test]
fn an_event_only_a_higher_layer_holds_walks_its_rows() {
    let local = rows(&["c"]);
    let seen = walk(
        &[("shook.toml", "name = \"m\"\n"), ("shook.local.toml", &local)],
        "pre-commit",
    );
    assert_eq!(seen, want(&[("shook.local.toml", "pre-commit", 0, "c")]));
}

fn first_row<R>(text: &str, f: impl FnOnce(Row<'_, renki_manifest::Toml>) -> R) -> R {
    stack(&[("shook.toml", text)], |s| {
        let mut walk = match Rows::new(s, "git", "pre-commit") {
            Outcome::Ok(rows) => rows,
            Outcome::Err(e) => panic!("the rows walk: {e}"),
        };
        match walk.step() {
            Maybe::Is(row) => f(row),
            Maybe::Isnt => panic!("a row"),
        }
    })
}

#[test]
fn a_row_answers_its_base_keys() {
    let text = "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\n\
                when = \"ci\"\npaths = [\"*.rs\", \"*.toml\"]\nstdin = \"pass\"\n";
    first_row(text, |row| {
        assert_eq!(row.key(), "git.pre-commit.0");
        assert_eq!(row.name().unwrap(), "fmt");
        let run: Vec<&str> = match row.run() {
            Outcome::Ok(run) => run.map(|a| a.unwrap()).collect(),
            Outcome::Err(e) => panic!("{e}"),
        };
        assert_eq!(run, ["cargo", "fmt"]);
        assert_eq!(row.when().unwrap(), Maybe::Is("ci"));
        let paths: Vec<&str> = match row.paths() {
            Outcome::Ok(Maybe::Is(paths)) => paths.map(|a| a.unwrap()).collect(),
            _ => panic!("paths"),
        };
        assert_eq!(paths, ["*.rs", "*.toml"]);
        assert_eq!(row.stdin().unwrap(), Maybe::Is(Stdin::Pass));
    });
}

#[test]
fn a_row_s_optional_keys_answer_none_where_it_has_none() {
    let text = "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\"]\n";
    first_row(text, |row| {
        assert_eq!(row.when().unwrap(), Maybe::Isnt);
        assert!(matches!(row.paths(), Outcome::Ok(Maybe::Isnt)));
        assert_eq!(row.stdin().unwrap(), Maybe::Isnt);
    });
}

#[test]
fn a_row_s_keys_are_walked_with_their_dotted_keys_and_a_table_s_with_its_name() {
    let text = "name = \"m\"\n[[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\"]\n\
                [git.pre-commit.answers]\ndeep = true\n";
    first_row(text, |row| {
        let mut keys = row.keys();
        let mut seen = Vec::new();
        while let Maybe::Is((own, key, _)) = keys.step() {
            seen.push((own.to_owned(), key.to_owned()));
        }
        assert_eq!(seen, [
            ("name".to_owned(), "git.pre-commit.0.name".to_owned()),
            ("run".to_owned(), "git.pre-commit.0.run".to_owned()),
            (
                "answers.deep".to_owned(),
                "git.pre-commit.0.answers.deep".to_owned()
            ),
        ]);
    });
}
