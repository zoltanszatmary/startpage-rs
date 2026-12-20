# startpage-rs
A simple, dynamically rendered, static start page for your homelab in Rust.

## Screenshots
![A screenshot of the start page in the browser.](figures/screenshot.png)

## Building & Running

Build the web app as a binary crate:

```sh
cargo build
```

Or you can run directly with Cargo (by default the server will listen on `0.0.0.0:3000`):

```sh
cargo run
```

Then open <http://127.0.0.1:3000> (or whichever address you bound to).

> [!TIP]
> For production use, you can build the app (or run from source) with the `--release` option.

## Configuration

Options are passed as command-line flags. Run `startpage-rs --help` for the
built-in reference.

| Flag       | Value                | Default       | Description                                             |
| ---------- | -------------------- | ------------- | ------------------------------------------------------- |
| `--title`  | string               | `Home Page`   | Title shown in the page header and the browser tab.     |
| `--bind`   | `SocketAddr` (`host:port`) | `0.0.0.0:3000` | Address and port the HTTP server binds to. Invalid values are rejected at startup. |
| `--help`   | -                    | -             | Print the help message and exit.                        |
| `--version`| -                    | -             | Print the version and exit.                             |

### Logging

Logging uses the [`tracing`](https://docs.rs/tracing) stack and is controlled
by the `RUST_LOG` environment variable.

| Variable   | Default                 | Description                                                                 |
| ---------- | ----------------------- | --------------------------------------------------------------------------- |
| `RUST_LOG` | `info,tower_http=debug` | Log filter directives (per-module levels). See the [`EnvFilter` syntax](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html). |

For example, you can raise the server's logging to debug level and silence HTTP request spans by running the app with:

```sh
RUST_LOG="debug,tower_http=warn" cargo run
```
