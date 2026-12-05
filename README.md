# `shook`

> Hooks declared once in a manifest, for git and for anything else that fires events.

A `shook.toml` says what runs on which event and under which conditions. The base schema lives here, as the crate `shook-schema`, and the reader that picks the rows a call matches and runs them comes after it. A front such as git-shook adds its own table to the schema by a declaration of its events and keeps only its integration.

Not ready to use yet.

## License

MPL-2.0.
