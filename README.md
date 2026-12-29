# TrayCore

TrayCore runs built-in Rust tray plugins in one Linux process. Each plugin
owns a StatusNotifierItem with its own icon, menu and lifecycle. A command
line client controls the host over the user's D-Bus session.

**This repository ships the core only.** The registry starts empty, so
running the host creates no icons. `traycore status` prints
`No plugins registered.` until you compile in a plugin.

## Build and run

Use a current stable Rust toolchain and a Linux desktop with a session bus.

```sh
cargo build --locked --release
./target/release/traycore --config config.toml
```

In another terminal on the same session bus:

```sh
./target/release/traycore status
./target/release/traycore --help
```

Only one process can own `org.traycore.Host` per session. Without `--config`,
the host reads `$XDG_CONFIG_HOME/traycore/config.toml` (default:
`~/.config/traycore/config.toml`). The minimal configuration is:

```toml
[plugins]
```

The optional `traycore.service` user unit expects `~/.local/bin/traycore`
and the default configuration path. Its sandbox permits Unix sockets only.

## Plugin interface

1. Implement `traycore::ksni::Tray` and a controller for its actions.
2. Provide a `fn(zbus::Connection, toml::Table) -> traycore::Start`.
   Return a boxed async block that calls `traycore::engine::serve` and
   maps registration errors to strings. Exit the controller when it receives
   the quit command so the host can release the icon before restarting it.
3. Add a `Plugin { name, start }` entry to `PLUGINS` in `src/main.rs` and
   rebuild. Names must be unique; `all` is reserved.
4. Add a `[plugins.NAME]` table with `enabled = true` to start the plugin
   automatically. Other keys in that table go to the startup function.

Plugins share the host's address space and permissions. Compile only
trusted code. The bundled [ksni](https://github.com/iovxw/ksni) fork
includes menu lifecycle and per-row updates for Quickshell. Menu access
assumes a combined watcher and host or a separate Quickshell host.
See `vendor/ksni/UNLICENSE` for the upstream license.

## Commands

```text
traycore status [NAME|all]
traycore start NAME|all
traycore stop NAME|all
traycore restart NAME|all
```

Commands affect the current session. `all` includes every registered plugin,
including those disabled at startup. The host stays available after `stop all`.

## Tests

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
dbus-run-session -- sh tests/session.sh
```

The session test uses `gdbus` and `timeout` on a private D-Bus session.

## License

TrayCore is licensed under the [GNU General Public License, version 3 only](LICENSE)
(`GPL-3.0-only`). The bundled `ksni` library retains its [Unlicense](vendor/ksni/UNLICENSE).
