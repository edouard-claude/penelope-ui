#!/bin/bash
# Teste la vraie socket locale sans utiliser la mémoire ni les identifiants du propriétaire.
set -eu
cd "$(dirname "$0")/.."

bin="${PENELOPE_BIN:-$PWD/../penelope/target/debug/penelope}"
test -x "$bin" || { echo "Construire penelope-cli ou définir PENELOPE_BIN" >&2; exit 1; }
export PENELOPE_HOME=$(mktemp -d /tmp/ui-qa.XXXXXX)
export PENELOPE_SECRETS=file
touch "$PENELOPE_HOME/.disposable-ui-test"
mkdir -p "$PENELOPE_HOME/config"
cat > "$PENELOPE_HOME/config/config.toml" <<'TOML'
[owner]
telegram_user_id = 12345
[providers.openrouter]
enabled = true
[providers.local]
enabled = true
base_url = "http://127.0.0.1:1/v1"
[models.routing.hybrid]
mode = "local_only"
local = "local:example"
[models.aliases]
main = "local:example"
fast = "local:example"
reasoning = "local:example"
summarizer = "local:example"
vision = "local:example"
image = "local:example"
embedding = "local:example"
tts = "local:example"
stt = "local:example"
TOML
env -i HOME="$HOME" PATH="$PATH" PENELOPE_HOME="$PENELOPE_HOME" PENELOPE_SECRETS=file PENELOPE_PASSPHRASE="$(openssl rand -hex 24)" "$bin" daemon >"$PENELOPE_HOME/log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; rm -rf -- "$PENELOPE_HOME"' EXIT
for i in $(seq 1 60);do test -S "$PENELOPE_HOME/state/rpc.sock" && break; sleep 0.25;done
test -S "$PENELOPE_HOME/state/rpc.sock" || { tail -6 "$PENELOPE_HOME/log";exit 1; }

cargo test --locked --manifest-path ../penelope/Cargo.toml -p penelope-companion --features host disposable_ -- --ignored
if [ -n "${PENELOPE_REAL_ARTIFACT_DIR:-}" ]; then
  cargo test --locked --manifest-path ../penelope/Cargo.toml -p penelope-companion --features host generated_agent_artifacts -- --ignored
fi
