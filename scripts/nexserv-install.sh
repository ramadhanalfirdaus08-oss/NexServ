#!/usr/bin/env bash
# NexServ — build & run inside Termux (Android, no root required).
#
# Prereqs (one-time):
#   pkg update && pkg install rust clang make pkg-config libsqlite
#
# Usage:
#   ./scripts/nexserv-install.sh            # install Rust deps + build release
#   ./scripts/nexserv-install.sh --run      # build (debug) and run
#
set -euo pipefail

PREFIX="${PREFIX:-/data/data/com.termux/files/usr}"
export PATH="$PREFIX/bin:$PATH"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BACKEND="$REPO_ROOT/backend"

log() { printf '\033[1;36m[nexserv]\033[0m %s\n' "$*"; }
die() { printf '\033[1;31m[nexserv] ERROR:\033[0m %s\n' "$*" >&2; exit 1; }

command -v cargo >/dev/null || die "cargo not found. Run: pkg install rust"
command -v pkg-config >/dev/null || die "pkg-config not found. Run: pkg install pkg-config"

# libsqlite3-sys (bundled by default, but system sqlite is faster to build).
export SQLX_OFFLINE="${SQLX_OFFLINE:-false}"

cd "$BACKEND"

if [[ "${1:-}" == "--run" ]]; then
    log "building debug binary…"
    cargo build
    log "starting nexserv on ${NEXSERV_HOST:-127.0.0.1}:${NEXSERV_PORT:-8443}"
    log "data dir: ${NEXSERV_DATA_DIR:-$HOME/.nexserv}"
    exec ./target/debug/nexserv
fi

log "building release binary (this can take a while on-device)…"
cargo build --release

BIN="$BACKEND/target/release/nexserv"
[[ -x "$BIN" ]] || die "build finished but binary missing: $BIN"

# Install a launcher into $PREFIX/bin so `nexserv` works from anywhere.
mkdir -p "$PREFIX/bin"
cat > "$PREFIX/bin/nexserv" <<EOF
#!/data/data/com.termux/files/usr/bin/sh
# NexServ launcher — restarts the server if it exits.
export NEXSERV_DATA_DIR="\${NEXSERV_DATA_DIR:-$HOME/.nexserv}"
export NEXSERV_HOST="\${NEXSERV_HOST:-127.0.0.1}"
export NEXSERV_PORT="\${NEXSERV_PORT:-8443}"
export RUST_LOG="\${RUST_LOG:-nexserv=info,tower_http=info}"
while true; do
  "$BIN" "\$@"
  echo "[nexserv] exited with \$? — restarting in 2s (Ctrl+C to stop)"
  sleep 2
done
EOF
chmod +x "$PREFIX/bin/nexserv"

log "done. Run: nexserv"
log "point the dashboard at: http://<phone-ip>:${NEXSERV_PORT:-8443}"
log "for LAN access set NEXSERV_HOST=0.0.0.0 before starting."
