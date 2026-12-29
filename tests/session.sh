#!/bin/sh
# Run inside dbus-run-session.
set -eu
bin=${1:-target/debug/traycore}
export XDG_CONFIG_HOME="$(mktemp -d)"
config=$XDG_CONFIG_HOME/traycore/config.toml
cleanup() {
    if [ -n "${pid:-}" ]; then
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
    fi
    rm -rf "$XDG_CONFIG_HOME"
}
trap cleanup EXIT
start() {
    "$bin" &
    pid=$!
    timeout 5 gdbus wait --session org.traycore.Host
}
if "$bin" --config "$XDG_CONFIG_HOME/missing.toml" 2>/dev/null; then exit 1; fi
test ! -e "$XDG_CONFIG_HOME/missing.toml"
start
cmp config.toml "$config"
echo '# user settings' >> "$config"
cp "$config" "$XDG_CONFIG_HOME/expected"
kill "$pid"
wait "$pid" || true
pid=
start
cmp "$XDG_CONFIG_HOME/expected" "$config"
for action in status start restart stop; do
    test "$("$bin" "$action" all)" = "No plugins registered."
done
if "$bin" start unknown 2>/dev/null; then exit 1; fi
test "$("$bin" status)" = "No plugins registered."
echo "Empty host and CLI: OK"
