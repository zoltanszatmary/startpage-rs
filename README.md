# startpage-rs
A simple, dynamically rendered, static start page for your homelab in Rust.

It is a deliberately minimal dashboard that links to a fixed, opinionated set of self-hosted services (qBittorrent, File Browser) at absolute paths relative to the serving host. It also enumerates the disks mounted on the host filesystem, showing each one's filesystem, mount point, and used/total space.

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
| `--log-level` | log level            | `info`        | Minimum log level: `error`, `warn`, `info`, `debug`, or `trace`. See [Logging](#logging). |
| `--help`   | -                    | -             | Print the help message and exit.                        |
| `--version`| -                    | -             | Print the version and exit.                             |

### Logging

Logging uses the [`tracing`](https://docs.rs/tracing) stack. The verbosity is
set with the `--log-level` flag (default `info`); the `RUST_LOG` environment
variable, if set, overrides it and accepts full per-module filter directives.

| Flag / Variable | Default | Description                                                                 |
| --------------- | ------- | --------------------------------------------------------------------------- |
| `--log-level`   | `info`  | Minimum log level: `error`, `warn`, `info`, `debug`, or `trace`.            |
| `RUST_LOG`      | unset   | Overrides `--log-level` when set. Supports [`EnvFilter` syntax](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html) for per-module levels. |

For example, run with warnings and errors only:

```sh
cargo run -- --log-level warn
```
