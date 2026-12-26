# Contributing

Review the [Hertz compiler architecture](https://github.com/hertz-language/hertz/tree/main/docs) before changing execution contracts. Keep infrastructure failures separate from assertion failures. Add deterministic tests and do not claim native `.hz` execution until the runtime adapter exists.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
