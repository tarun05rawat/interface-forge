# Interface Forge

`interface-forge` is a Rust CLI for validating system interface definitions and generating strongly typed Rust code from them.

I built this project to mirror the kind of internal tooling work that scales engineering teams: taking structured but error-prone system definitions, checking them for consistency, and turning them into code that downstream components can use safely.

## Why this project exists

Complex embedded and controls-heavy systems often depend on shared interface definitions:

- which controllers exist
- which signals each controller publishes
- what topic or message ID a signal maps to
- how data should be represented consistently across teams

When those definitions drift or contain collisions, the bugs are expensive. This tool validates a simple schema and generates typed Rust output that can be imported by downstream tooling.

## Features

- Validates interface definition files
- Detects duplicate controller IDs
- Detects duplicate signal topic IDs
- Verifies that signals reference known controllers
- Generates a typed Rust module from the validated schema
- Prints a human-readable summary for review

## Example usage

```bash
cargo run -- validate examples/vehicle_interfaces.json
cargo run -- generate-rust examples/vehicle_interfaces.json generated/interfaces.rs
```

## Example schema

See [examples/vehicle_interfaces.json](examples/vehicle_interfaces.json).

## Output

The `generate-rust` command writes a Rust module containing:

- `Controller` enum
- `SignalDefinition` struct
- `SIGNALS` constant slice

This makes interface metadata easy to inspect from downstream tooling without hand-maintaining duplicated definitions.

## Notes

This project was created in an environment without a Rust toolchain installed, so I was not able to compile it here. The code and structure are designed to be immediately usable once `rustc` and `cargo` are available locally.
# interface-forge
