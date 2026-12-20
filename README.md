# SigmaOS-guide-docs

Documentation aggregation component: models documentation entries
(section/title/content/order), extracts markdown headings with anchors,
and compiles ordered doc sets — the engine behind the SigmaOS docs site.

> **Consolidation:** this repo is consolidated into
> [SigmaOS-api-documentation](https://github.com/AaryanSinghChauhan09/SigmaOS-api-documentation)
> (working implementation) and archived; kept for reference.
> See `COMPONENT.toml` `[consolidation]`.

- **Category:** Documentation
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- [COMPONENT.toml](COMPONENT.toml) — component contract
- [STATUS.md](STATUS.md) — working status and agent rules
