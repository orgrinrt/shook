//! Reading a manifest and a declaration into memory the binary allocates,
//! once more at the size a short shelf names.

use notko::{Maybe, Outcome};
use renki_config::{Layer, Literal, Stack, Store, StoreShelf, Value, stacked};
use renki_manifest::{BadRead, Manifest, Room, Shelf, Toml, TomlDocument, Unread};
use shook_schema::Declaration;
use tomlfuse_parse::{Node, nodes_for};

use crate::refused::Refused;

/// How long each shelf of a room is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sizes {
    text:     usize,
    spelling: usize,
    nodes:    usize,
    path:     usize,
    layers:   usize,
}

impl Sizes {
    /// What a first read is given, enough for a manifest of a few layers.
    const FIRST: Sizes = Sizes {
        text:     64 * 1024,
        spelling: 16 * 1024,
        nodes:    4096,
        path:     16 * 1024,
        layers:   16,
    };

    /// These sizes with `shelf` grown to what the read wanted, and, for the
    /// text, the nodes and the spelling a text of that length can need. The
    /// node shelf names one more than it held, the least the parser is known
    /// to want, so it is grown to what a text of the room's length can need.
    fn grown(self, shelf: Shelf, wanted: usize) -> Sizes {
        let mut s = self;
        match shelf {
            Shelf::Text => {
                s.text = wanted;
                s.nodes = s.nodes.max(nodes_for(wanted));
                s.spelling = s.spelling.max(wanted);
            },
            Shelf::Spelling => s.spelling = wanted,
            Shelf::Nodes => s.nodes = wanted.max(nodes_for(s.text)),
            Shelf::Path => s.path = wanted,
            Shelf::Layer => s.layers = wanted,
        }
        s
    }
}

/// One read of a manifest at `sizes`: what `f` answered over it, or the
/// sizes to read once more at, with the line that named them.
enum Attempt<T> {
    Done(Result<T, Refused>),
    Grow(Sizes, Refused),
}

/// The manifest whose base is `path`, read with its layers and handed to
/// `f`, or the refusal as one line, `<file>:<line>: <what>`. A shelf of the
/// room that falls short is grown to what the read wanted and the manifest
/// read once more.
pub fn manifest<T>(
    path: &str,
    f: impl FnOnce(&Manifest<'_>) -> Result<T, Refused>,
) -> Result<T, Refused> {
    let mut f = Some(f);
    match attempt(path, Sizes::FIRST, &mut f) {
        Attempt::Done(r) => r,
        Attempt::Grow(sizes, _) => {
            match attempt(path, sizes, &mut f) {
                Attempt::Done(r) => r,
                Attempt::Grow(_, line) => Err(line),
            }
        },
    }
}

fn attempt<T, F: FnOnce(&Manifest<'_>) -> Result<T, Refused>>(
    path: &str,
    sizes: Sizes,
    f: &mut Option<F>,
) -> Attempt<T> {
    let mut text = vec![0u8; sizes.text];
    let mut spelling = vec![0u8; sizes.spelling];
    let mut nodes = vec![Node::EMPTY; sizes.nodes];
    let mut paths = vec![0u8; sizes.path];
    let mut layers = vec![Maybe::Isnt; sizes.layers];
    let mut room = Room::new(
        &mut text[..],
        &mut spelling[..],
        &mut nodes[..],
        &mut paths[..],
        &mut layers[..],
    );
    match Manifest::find(path, &mut room) {
        Outcome::Ok(m) => {
            match f.take() {
                Some(f) => Attempt::Done(f(&m)),
                None => Attempt::Done(Err(Refused::new(format!("{path}: read twice")))),
            }
        },
        Outcome::Err(
            e @ BadRead::Room {
                shelf,
                exhausted,
                ..
            },
        ) => {
            Attempt::Grow(
                sizes.grown(shelf, exhausted.wanted),
                Refused::new(e.to_string()),
            )
        },
        Outcome::Err(e) => Attempt::Done(Err(Refused::new(e.to_string()))),
    }
}

/// The declaration in the file `path`, read through the TOML store and
/// checked whole, handed to `f`, or the refusal as one line.
pub fn declaration<T>(
    path: &str,
    f: impl FnOnce(&Declaration<'_, Toml>) -> Result<T, Refused>,
) -> Result<T, Refused> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Refused::new(format!("{path} cannot be read: {e}")))?;
    let mut nodes = vec![Node::EMPTY; nodes_for(text.len())];
    let mut none: [u8; 0] = [];
    let need = match Toml::read(&text, &mut (&mut nodes[..], &mut none[..])) {
        Outcome::Err(Unread::Short(short)) if short.shelf() == StoreShelf::Spelling => {
            short.exhausted().wanted
        },
        _ => 0,
    };
    let mut spelling = vec![0u8; need];
    let mut shelves = (&mut nodes[..], &mut spelling[..]);
    let doc: TomlDocument<'_> = match Toml::read(&text, &mut shelves) {
        Outcome::Ok(doc) => doc,
        Outcome::Err(Unread::Refused(kind, line)) => {
            return Err(Refused::new(format!("{path}:{line}: {kind}")));
        },
        Outcome::Err(Unread::Short(short)) => {
            return Err(Refused::new(format!(
                "{path}: the {} shelf holds {}, and the read wants at least {}",
                short.shelf(),
                short.exhausted().had,
                short.exhausted().wanted
            )));
        },
    };
    let declaration = match Declaration::<Toml>::read(doc) {
        Outcome::Ok(d) => d,
        Outcome::Err(bad) => {
            let slots = [Maybe::Is(Layer::new(renki_config::Part::Base, path, doc))];
            let line = match &slots[0] {
                Maybe::Is(layer) => crate::refused::line_of(layer, bad.key()),
                Maybe::Isnt => 1,
            };
            return Err(Refused::new(format!("{path}:{line}: {bad}")));
        },
    };
    f(&declaration)
}

/// The manifest's own `name`, a string holding no newline, which prefixes
/// its rows' names.
pub fn name<'a>(stack: &Stack<'a, Toml>, file: &str) -> Result<&'a str, Refused> {
    match stacked(stack, "name") {
        Outcome::Ok(Maybe::Is((layer, Value::Stored(Literal::Str(name))))) => {
            if name.contains('\n') {
                Err(Refused::at(
                    layer,
                    "name",
                    "name holds a newline, which no line can carry",
                ))
            } else {
                Ok(name)
            }
        },
        Outcome::Ok(Maybe::Is((layer, _))) => Err(Refused::at(layer, "name", "name is not text")),
        Outcome::Ok(Maybe::Isnt) => {
            Err(Refused::new(format!("{file}: the manifest names no name")))
        },
        Outcome::Err(e) => Err(Refused::at(e.layer(), e.key(), e)),
    }
}

/// The layer of `stack` that is the base, and its `defaults` layer where it
/// has one.
pub fn always_read<'a, St: Store>(
    stack: &Stack<'a, St>,
) -> (Maybe<Layer<'a, St>>, Maybe<Layer<'a, St>>) {
    let (mut base, mut defaults) = (Maybe::Isnt, Maybe::Isnt);
    for slot in stack.layers() {
        if let Maybe::Is(layer) = slot {
            match layer.part() {
                renki_config::Part::Base => base = Maybe::Is(*layer),
                renki_config::Part::Layer(n) if n.is_defaults() => defaults = Maybe::Is(*layer),
                renki_config::Part::Layer(_) => {},
            }
        }
    }
    (base, defaults)
}
