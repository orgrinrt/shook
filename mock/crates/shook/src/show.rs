//! The kept rows printed in the form a POSIX front reads, so no front parses
//! TOML.

use std::fmt::Write;

use crate::select::Selected;

/// One block a kept row, each line carrying its role so no value is taken for
/// the frame: `name <full name>`, `dir <directory>`, `arg <argument>` for each
/// argument of its `run`, `key <key>=<value>` for each key its front declares;
/// then an empty line. A value never holds a newline, since the read refuses
/// one, so no line of a block is empty.
pub fn blocks(selected: &Selected) -> String {
    let mut out = String::new();
    for row in &selected.rows {
        let _ = writeln!(out, "name {}", row.full);
        let _ = writeln!(out, "dir {}", row.dir.display());
        for arg in &row.run {
            let _ = writeln!(out, "arg {arg}");
        }
        for (key, value) in &row.keys {
            let _ = writeln!(out, "key {key}={value}");
        }
        out.push('\n');
    }
    out
}
