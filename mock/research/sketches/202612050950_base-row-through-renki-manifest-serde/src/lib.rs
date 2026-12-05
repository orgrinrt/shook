//! Whether a shook row can be read through `renki-manifest-serde` into a
//! derived type: the base keys, a key a front declares at run time, and a
//! stack of any store, as the schema crate reads.

#![no_std]

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{Layer, Part, Stack};
use renki_manifest::Toml;
use serde::Deserialize;
use serde::de::{self, SeqAccess, Visitor};

/// The base keys of a row, as the round has them, refusing any other key.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseRow<'a> {
    #[serde(borrow)]
    pub name:  &'a str,
    #[serde(borrow)]
    pub run:   Texts<'a>,
    #[serde(borrow)]
    pub when:  Option<&'a str>,
    #[serde(borrow)]
    pub paths: Option<Texts<'a>>,
    #[serde(borrow)]
    pub stdin: Option<&'a str>,
}

/// The control: the same base keys with no `deny_unknown_fields`, so a key
/// the type does not name is passed over unread.
#[derive(Debug, Deserialize)]
pub struct UncheckedRow<'a> {
    #[serde(borrow)]
    pub name: &'a str,
    #[serde(borrow)]
    pub run:  Texts<'a>,
}

/// A manifest of one `git` row read as the control.
#[derive(Debug, Deserialize)]
pub struct UncheckedManifest<'a> {
    #[serde(borrow)]
    pub name: &'a str,
    #[serde(borrow)]
    pub git:  UncheckedGit<'a>,
}

/// The front `git` of the control, one row of `pre-commit` as a sequence of
/// one.
#[derive(Debug, Deserialize)]
pub struct UncheckedGit<'a> {
    #[serde(borrow, rename = "pre-commit")]
    pub pre_commit: [UncheckedRow<'a>; 1],
}

/// A list of text with no allocator: up to eight items kept in place.
#[derive(Debug, Default)]
pub struct Texts<'a> {
    pub items: [&'a str; 8],
    pub len:   usize,
}

impl<'de: 'a, 'a> Deserialize<'de> for Texts<'a> {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Texts<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of text")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Texts<'de>, A::Error> {
                let mut out = Texts::default();
                while let Some(item) = seq.next_element::<&'de str>()? {
                    if out.len == out.items.len() {
                        return Err(de::Error::custom("more than eight items"));
                    }
                    out.items[out.len] = item;
                    out.len += 1;
                }
                Ok(out)
            }
        }
        d.deserialize_seq(V)
    }
}

/// The rows of one event, up to four, with no allocator.
#[derive(Debug, Default)]
pub struct Rows<'a> {
    pub rows: [Option<BaseRow<'a>>; 4],
    pub len:  usize,
}

impl<'de: 'a, 'a> Deserialize<'de> for Rows<'a> {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Rows<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an array of tables")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Rows<'de>, A::Error> {
                let mut out = Rows::default();
                while let Some(row) = seq.next_element::<BaseRow<'de>>()? {
                    if out.len == out.rows.len() {
                        return Err(de::Error::custom("more than four rows"));
                    }
                    out.rows[out.len] = Some(row);
                    out.len += 1;
                }
                Ok(out)
            }
        }
        d.deserialize_seq(V)
    }
}

/// The front `git`, named in the type: a derive names every table it reads
/// at compile time.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Git<'a> {
    #[serde(borrow, rename = "pre-commit")]
    pub pre_commit: Rows<'a>,
}

/// A manifest of the front `git` alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest<'a> {
    #[serde(borrow)]
    pub name: &'a str,
    #[serde(borrow)]
    pub git:  Git<'a>,
}

/// The shelves a document is parsed into.
pub type Shelves<'r> = (&'r mut [tomlfuse_parse::Node], &'r mut [u8]);

/// `text` parsed as the base `shook.toml` into `shelves`, stacked alone in
/// `slots` and read as `T`.
pub fn read_in<'r, T: Deserialize<'r>>(
    text: &'r str,
    shelves: &'r mut Shelves<'r>,
    slots: &'r mut [Maybe<Layer<'r, Toml>>; 1],
) -> Result<T, renki_manifest_serde::BadSchema<'r>> {
    let doc = match <Toml as renki_config::Store>::parse(text, shelves) {
        Outcome::Ok(Outcome::Ok(doc)) => doc,
        _ => panic!("the text parses"),
    };
    slots[0] = Maybe::Is(Layer::<Toml>::new(Part::Base, "shook.toml", doc));
    let stack = match Stack::new(&slots[..]) {
        Outcome::Ok(stack) => stack,
        Outcome::Err(_) => panic!("the stack checks"),
    };
    renki_manifest_serde::from_view::<T>(stack)
}

/// Attempt 3: a front's key kept beside the base keys by flattening them in.
#[cfg(feature = "flatten")]
#[derive(Debug, Deserialize)]
pub struct RowWithFrontKeys<'a> {
    #[serde(borrow, flatten)]
    pub base:    BaseRow<'a>,
    #[serde(borrow)]
    pub matcher: Option<&'a str>,
}

/// Attempt 4: the read over a stack of any store, as `shook-schema` reads.
#[cfg(feature = "generic")]
pub fn read_any<'r, St: renki_config::Store>(view: Stack<'r, St>) -> Option<BaseRow<'r>> {
    renki_manifest_serde::from_view::<BaseRow<'r>>(view).ok()
}
