#!/usr/bin/env bash
# Exercise GTK on a headless Wayland compositor and a private session bus.
set -euo pipefail
if [[ ${1:-} != --inside ]]; then
  exec dbus-run-session -- bash "$0" --inside "${1:-src-tauri/target/debug/tokenbar}"
fi
binary=$(realpath "$2")
scratch=$(mktemp -d)
cleanup() {
  kill "${app_pid:-}" "${panel_pid:-}" "${weston_pid:-}" 2>/dev/null || true
  wait || true
  rm -rf "$scratch"
}
trap cleanup EXIT
unset DISPLAY
export HOME="$scratch" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export XDG_RUNTIME_DIR="$scratch/runtime" XDG_CACHE_HOME="$scratch/cache"
export XDG_SESSION_TYPE=wayland GDK_BACKEND=wayland WAYLAND_DISPLAY=wayland-test
export LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
mkdir -m 700 -p "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/tokenbar"
echo '{"refresh_mode":"manual","auto_check_updates":false,"language":"en","show_tray_tokens":true,"tray_quota_providers":["codex","claude"]}' > "$XDG_CONFIG_HOME/tokenbar/settings.json"
weston --backend=headless-backend.so --socket="$WAYLAND_DISPLAY" --no-config --idle-time=0 >"$scratch/weston.log" 2>&1 &
weston_pid=$!
timeout 15 bash -c 'until [[ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]]; do sleep 0.1; done' || { cat "$scratch/weston.log"; exit 1; }
/usr/bin/python3 "$(dirname "$0")/ci-linux-panel.py" accept > "$scratch/item" &
panel_pid=$!
WAYLAND_DEBUG=client "$binary" 2>"$scratch/client.log" &
app_pid=$!
timeout 60 bash -c 'until [[ -s "$1/item" ]] && grep -q "set_title(.*TokenBar" "$1/client.log" && grep -q "wl_surface.*attach(.*wl_buffer" "$1/client.log"; do sleep 0.2; done' _ "$scratch" || { tail -40 "$scratch/client.log"; exit 1; }
label=$(gdbus call --session --dest "$(head -1 "$scratch/item")" --object-path /StatusNotifierItem \
  --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierItem XAyatanaLabel)
echo "Wayland AppIndicator label: $label"
[[ $label == *"Codex — · Claude — · 0"* ]]
kill -0 "$app_pid"
echo "Wayland window and AppIndicator passed."
