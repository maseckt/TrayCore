# TrayCore

TrayCore runs built-in Rust tray plugins in one Linux process. Each plugin
owns a StatusNotifierItem with its own icon, menu and lifecycle. A command
line client controls the host over the user's D-Bus session.

**This repository ships the core only.** The registry starts empty, so
running the host creates no icons. `traycore status` prints
`No plugins registered.` until you compile in a plugin.

## Arch Linux

Install `base-devel` and a current Rust toolchain. Run `makepkg` as your
regular user from the checkout:

```sh
git clone https://github.com/maseckt/TrayCore.git
cd TrayCore
makepkg -si
systemctl --user daemon-reload
systemctl --user enable --now traycore.service
traycore status
```

The package installs `/usr/bin/traycore` and a systemd user unit. The unit
starts with `graphical-session.target`. If your compositor does not start
that target, use `systemctl --user start traycore.service` in its startup
commands instead. Older user units and binaries in `~/.local/bin` may take
precedence over the package. Check `systemctl --user cat traycore` and
`command -v traycore` if an old build still runs.

This PKGBUILD intentionally reads the local working tree, including
uncommitted source files. It is for local builds from a full checkout.
After editing plugins, run `cargo check` to update `Cargo.lock` if
dependencies changed, then rebuild and reinstall:

```sh
makepkg -sfi
systemctl --user daemon-reload
systemctl --user restart traycore.service
```

`-f` replaces an existing package archive of the same version. Build files
go under `target/makepkg/` to keep makepkg cleanup away from `src/`.
Add any extra build and runtime dependencies required by your plugins to
the PKGBUILD. The service sandbox allows Unix sockets only by default;
review its restrictions for your plugins.

## Manual build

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
the host creates `$XDG_CONFIG_HOME/traycore/config.toml` (default:
`~/.config/traycore/config.toml`) from the embedded `config.toml` on first
launch. Existing files are preserved across upgrades. Explicit `--config`
paths must already exist. The minimal configuration is:

```toml
[plugins]
```

## Plugin interface

1. Implement `traycore::ksni::Tray` and a controller for its actions.
2. Provide a `fn(zbus::Connection, toml::Table) -> traycore::Start`.
   Return a boxed async block that calls `traycore::engine::serve` and
   maps registration errors to strings. Exit the controller when it receives
   the quit command so the host can release the icon before restarting it.
3. Place the module under `src/plugins/`, declare it in `src/plugins/mod.rs`
   and add a `Plugin { name, start }` entry to `PLUGINS` there. Rebuild.
   Names must be unique; `all` is reserved.
4. Add a `[plugins.NAME]` table with `enabled = true` to start the plugin
   automatically. Other keys in that table go to the startup function.
   Restart the host after changing the configuration.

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
