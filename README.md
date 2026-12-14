# kdn

`kdn` is the command line interface of [Kaiden](https://github.com/openkaiden/kaiden). It lists, deletes and connects to the sandboxes of a running Kaiden application, through the REST API that Kaiden exposes on `127.0.0.1`.

It runs on Linux, macOS and Windows.

## Build

```sh
cargo build --release
```

The binary is `target/release/kdn` (`kdn.exe` on Windows).

## Usage

Kaiden must be running.

```sh
kdn sandbox list                 # sandboxes of every gateway
kdn sandbox list -o json         # same, as JSON
kdn sandbox delete <name>
kdn sandbox terminal <name>      # shell in the sandbox (/bin/sh)
kdn sandbox terminal <name> -- ls -la
kdn sandbox agent <name>         # interactive agent session
```

`sandbox` can be shortened to `sbx`, `list` to `ls` and `delete` to `rm`.

`--gateway <name>` restricts a command to one gateway. Without it, `list` covers every gateway and the other commands look for the gateway that has the sandbox; they fail if several gateways have a sandbox with that name.

## How kdn finds Kaiden

Kaiden writes its port and access token to an `api-port` file. `kdn` reads the first one it finds:

1. `$KAIDEN_HOME_DIR/api-port`, when `KAIDEN_HOME_DIR` is set;
2. `.electron-user-data/api-port` in the current folder or one of its parents: a Kaiden started in development mode from that checkout;
3. `~/.local/share/kaiden/api-port`: the installed application (`%USERPROFILE%\.local\share\kaiden\api-port` on Windows).

To target a development instance from another folder:

```sh
KAIDEN_HOME_DIR=/path/to/kaiden/.electron-user-data kdn sandbox list
```

## API types

The types of the API responses are not written here: they come from the [`kdn-api-server`](https://github.com/openkaiden/kdn-api/tree/main/api-server) crate, generated from the OpenAPI specification of the local API server.

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
