# kdn

`kdn` is the command line interface of [Kaiden](https://github.com/openkaiden/kaiden).

It runs on Linux, macOS and Windows.

## Build

```sh
cargo build --release
```

The binary is `target/release/kdn` (`kdn.exe` on Windows).

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
