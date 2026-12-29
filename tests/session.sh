#!/bin/sh
# Run inside dbus-run-session.
set -eu
bin=${1:-target/debug/traycore}
"$bin" --config config.toml &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" || true' EXIT
timeout 5 gdbus wait --session org.traycore.Host
for action in status start restart stop; do
    test "$("$bin" "$action" all)" = "No plugins registered."
done
if "$bin" start unknown 2>/dev/null; then exit 1; fi
test "$("$bin" status)" = "No plugins registered."
echo "Empty host and CLI: OK"
