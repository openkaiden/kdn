# kdn

`kdn` is the command line interface of [Kaiden](https://github.com/openkaiden/kaiden).

It runs on Linux, macOS and Windows.

## Build

```sh
cargo build --release
```

The binary is `target/release/kdn` (`kdn.exe` on Windows).

## How kdn finds Kaiden

Kaiden writes its port and access token to an `api-port` file. `kdn` reads the first one it finds:

1. `$KAIDEN_HOME_DIR/api-port`, when `KAIDEN_HOME_DIR` is set;
2. `.electron-user-data/api-port` in the current folder or one of its parents: a Kaiden started in development mode from that checkout;
3. `~/.local/share/kaiden/api-port`: the installed application (`%USERPROFILE%\.local\share\kaiden\api-port` on Windows).

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
