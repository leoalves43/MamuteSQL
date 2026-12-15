#!/usr/bin/env bash
# End-to-end check of the SSH tunnel against a throwaway unprivileged sshd (no root, port 2299).
set -euo pipefail
cd "$(dirname "$0")/.."
dir=$(mktemp -d)
trap 'docker rm -f mamutesql-tunnel-pg >/dev/null 2>&1 || true; kill "${sshd_pid:-0}" 2>/dev/null || true; ssh-keygen -R "[127.0.0.1]:2299" >/dev/null 2>&1 || true; rm -rf "$dir"' EXIT
ssh-keygen -q -t ed25519 -N "" -f "$dir/host"
ssh-keygen -q -t ed25519 -N "" -f "$dir/client"
cp "$dir/client.pub" "$dir/authorized_keys"
cat > "$dir/sshd_config" <<CONF
Port 2299
ListenAddress 127.0.0.1
HostKey $dir/host
AuthorizedKeysFile $dir/authorized_keys
PidFile $dir/sshd.pid
PasswordAuthentication no
UsePAM no
StrictModes no
AllowTcpForwarding yes
CONF
"$(command -v sshd)" -D -f "$dir/sshd_config" -e 2>"$dir/sshd.log" &
sshd_pid=$!
sleep 1
# A throwaway Postgres so the test can prove a real database answers through the tunnel.
docker rm -f mamutesql-tunnel-pg >/dev/null 2>&1 || true
docker run -d --name mamutesql-tunnel-pg -e POSTGRES_PASSWORD=mamutesql -p 127.0.0.1:55432:5432 postgres:17 >/dev/null
until docker exec mamutesql-tunnel-pg pg_isready -U postgres -h 127.0.0.1 >/dev/null 2>&1; do sleep 1; done
MAMUTESQL_TEST_PG_PORT=55432 MAMUTESQL_TEST_SSH_PORT=2299 MAMUTESQL_TEST_SSH_KEY="$dir/client" MAMUTESQL_TEST_SSH_USER="$(id -un)" \
  cargo test -p mamutesql-tunnel -- --ignored --nocapture
