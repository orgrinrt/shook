//! A row of `held!` that can never match, its variant being named by an
//! earlier row, stops the build: the `match` the macro expands to refuses an
//! unreachable pattern at error. It proves that and no more; a row whose
//! pattern is a wildcard standing for a variant with no row builds.

#[macro_use]
#[path = "../common/held.rs"]
mod held;

enum Refusal {
    Plain,
    Other,
}

held! {
    &'static str, Refusal,
    Refusal::Plain => ["a"],
    Refusal::Other => ["b"],
    Refusal::Plain => ["c"],
}

fn main() {
    for refusal in [Refusal::Plain, Refusal::Other] {
        let _ = row_of(&refusal);
    }
    let _ = fixtures();
}
