//! Every manifest read and every front table checked against the
//! declarations handed in.

use notko::Maybe;
use renki_config::Walk;
use renki_manifest::Toml;
use shook_schema::{Declaration, Unchecked};

use crate::read;
use crate::refused::{Refused, line_of};
use crate::select::checked;

/// What a check found: a line for each front table no declaration covers,
/// and each refusal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// One line a front table none of the declarations covers.
    pub unchecked: Vec<String>,
    /// One line a manifest or a declaration that does not read.
    pub refused:   Vec<Refused>,
}

/// Read every declaration of `fronts` and every manifest of `manifests`, and
/// check each manifest's front tables against every declaration.
pub fn check(fronts: &[String], manifests: &[String]) -> Found {
    let mut found = Found::default();
    let mut names = Vec::new();
    for front in fronts {
        match read::declaration(front, |d| Ok(d.front().to_owned())) {
            Ok(name) => names.push(name),
            Err(e) => found.refused.push(e),
        }
    }
    for file in manifests {
        let read = read::manifest(file, |m| {
            let view = m.view();
            read::name(&view, file)?;
            let mut lines = Vec::new();
            let mut tables = Unchecked::new(&view, |top: &str| names.iter().any(|n| n == top));
            while let Maybe::Is((layer, key)) = tables.step() {
                let top = key.split('.').next().unwrap_or(key);
                lines.push(format!(
                    "{}:{}: {top} is a table no front declaration handed in covers",
                    layer.label(),
                    line_of(layer, top)
                ));
            }
            let mut refusals = Vec::new();
            for front in fronts {
                let each = |d: &Declaration<'_, Toml>| checked(d, m);
                if let Err(e) = read::declaration(front, each) {
                    refusals.push(e);
                }
            }
            Ok((lines, refusals))
        });
        match read {
            Ok((lines, refusals)) => {
                found.unchecked.extend(lines);
                for r in refusals {
                    if !found.refused.contains(&r) {
                        found.refused.push(r);
                    }
                }
            },
            Err(e) => found.refused.push(e),
        }
    }
    found
}
