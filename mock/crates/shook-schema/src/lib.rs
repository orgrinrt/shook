//! The shape of a manifest of hooks, as contracts.
//!
//! A manifest is a base `shook.toml` and its layers. Beside `meta`, it holds
//! its own `name` and one table per front, in which every event of that front
//! is an array of tables, one table a row. A row has the base keys every
//! front shares, `name`, `run`, `when`, `paths`, `stdin`, `async`, `miss` and
//! `budget`, and the keys its front declares, and nothing else.
//!
//! A front declares its doors, its events and its row keys in a TOML file of
//! its own, read here as a [`Declaration`], and [`check`] walks the front's
//! table of a manifest against it. [`Rows`] walks the rows of one event over
//! the layers, lowest first, as the merge hands them.
//!
//! Everything here is read off a stack `renki-config` has already checked,
//! over any [`Store`], so this crate reads no file, runs nothing and allocates
//! nothing; every string it hands out borrows the documents. The types of
//! renki-config its public signatures name, and those these name in turn, are
//! re-exported here.
//!
//! [`Store`]: renki_config::Store

#![no_std]
#![forbid(unsafe_code)]

mod budget;
mod check;
mod declaration;
mod event;
mod miss;
mod name;
mod refusal;
mod row;
mod rows;
mod stdin;
mod unchecked;
mod word;

pub use budget::Budget;
pub use check::check;
pub use declaration::{BadDeclaration, Declaration};
pub use event::{Doors, Event, Events};
pub use miss::{Miss, MissWords};
pub use name::manifest_name;
pub use refusal::{BadRow, Fault};
// The types of renki-config the signatures above name, and those these name in
// turn, so a reader names what it is handed through this crate.
pub use renki_config::{
    BadLayer,
    BadMerge,
    BadStack,
    BadTable,
    BadValue,
    Declared,
    Got,
    Layer,
    ListRun,
    ListValue,
    Literal,
    Meta,
    Part,
    Stack,
    Text,
};
pub use row::{Row, RowKeys};
pub use rows::Rows;
pub use stdin::{Stdin, StdinWords};
pub use unchecked::Unchecked;
