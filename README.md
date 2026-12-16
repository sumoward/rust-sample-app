# Rust Sample App

[![CI](https://github.com/sumoward/rust-sample-app/actions/workflows/ci.yml/badge.svg)](https://github.com/sumoward/rust-sample-app/actions/workflows/ci.yml) [![Rust](https://img.shields.io/badge/Rust-Cargo-dea584.svg)](Cargo.toml)

A small command-line tool that counts lines, words, and characters in UTF-8 text.

## Run it

With [stable Rust and Cargo](https://rustup.rs/) installed, pass a file path or pipe text into the app:

```sh
cargo run -- tests/fixtures/sample.txt
printf 'hello world\n' | cargo run
cargo run -- --help
```

With no file path (or with `-`), the app reads standard input to EOF. For the piped example, it prints:

```text
Lines: 1
Words: 2
Characters: 12
```

An unterminated final line counts as a line. Words are separated by Unicode whitespace, and characters are Unicode scalar values, including whitespace and line endings.

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Documentation

- Wiki: https://github.com/sumoward/rust-sample-app/wiki
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Security: [SECURITY.md](SECURITY.md)
- Code of conduct: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

## Licence

MIT — see [LICENSE](LICENSE).
