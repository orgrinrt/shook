# `shook`

> Hooks declared once in a manifest and run by one binary, for git, for an agent harness, and for anything else that fires events.

A `shook.toml` says what runs on which event, in which paths and under which conditions, and `shook` reads it, picks the rows a call matches and runs them. The base schema, the parser and the evaluator live here. A front such as git-shook adds its own table to the schema and keeps only its integration.

Not ready to use yet.

## License

MPL-2.0.
