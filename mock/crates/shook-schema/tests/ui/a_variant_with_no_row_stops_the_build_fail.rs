//! A variant that no row of `held!` names stops the build: the macro expands to
//! a `match` over the enum with one arm for each row's pattern and no other.
//! It proves that and no more; a row whose pattern is a wildcard builds.

#[macro_use]
#[path = "../common/held.rs"]
mod held;

enum Refusal<'a> {
    Plain,
    Carries(&'a str),
    Left,
}

held! {
    &'static str, Refusal<'_>,
    Refusal::Plain => ["a"],
    Refusal::Carries(_) => ["b"],
}

fn main() {
    for refusal in [Refusal::Plain, Refusal::Carries("x"), Refusal::Left] {
        let _ = row_of(&refusal);
    }
    let _ = fixtures();
}
