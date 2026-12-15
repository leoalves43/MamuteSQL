#!/usr/bin/env bash
# End-to-end check of the SSH tunnel against a throwaway unprivileged sshd (no root, port 2299).
set -euo pipefail
cd "$(dirname "$0")/.."
dir=$(mktemp -d)
trap 'kill "${sshd_pid:-0}" 2>/dev/null || true; ssh-keygen -R "[127.0.0.1]:2299" >/dev/null 2>&1 || true; rm -rf "$dir"' EXIT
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
MAMUTESQL_TEST_SSH_PORT=2299 MAMUTESQL_TEST_SSH_KEY="$dir/client" MAMUTESQL_TEST_SSH_USER="$(id -un)" \
  cargo test -p mamutesql-tunnel -- --ignored --nocapture
