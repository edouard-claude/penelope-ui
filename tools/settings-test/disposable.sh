#!/bin/sh
cd "$(dirname "$0")/../.." || exit 1
set -eu
core=${PENELOPE_SOURCE:-"$PWD/../penelope"}
bin="$core/target/debug/penelope"
umask 077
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
env -i HOME="$PENELOPE_HOME" PATH="$PATH" PENELOPE_HOME="$PENELOPE_HOME" PENELOPE_SECRETS=file PENELOPE_PASSPHRASE="$(openssl rand -hex 24)" "$bin" daemon >"$PENELOPE_HOME/log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; rm -rf "$PENELOPE_HOME"' EXIT
for i in $(seq 1 60);do test -S "$PENELOPE_HOME/state/rpc.sock" && break; sleep 0.25;done
test -S "$PENELOPE_HOME/state/rpc.sock" || { tail -6 "$PENELOPE_HOME/log";exit 1; }

if [ "$#" -gt 0 ]; then
  # L'iPhone doit recevoir un vrai contexte sur un fil déjà lié au daemon.
  mkdir -p "$PENELOPE_HOME/companion"
  "$bin" --json session new ui-main | python3 -c '
import json, re, sys
sid = json.load(sys.stdin)["id"]
assert re.fullmatch(r"s_[A-Za-z0-9_]+", sid)
sys.stdout.write(sid)' > "$PENELOPE_HOME/companion/ui-main" || exit 1
  env -i HOME="$PENELOPE_HOME" PATH="$PATH" PENELOPE_HOME="$PENELOPE_HOME" PENELOPE_SECRETS=file PENELOPE_ADMIN="$PENELOPE_ADMIN" "$@"
else
  (cd "$core" && cargo test --locked -p penelope-companion --features host settings::rpc::disposable -- --ignored)
fi
