#!/usr/bin/env bash
# Runs the Postgres integration tests against throwaway Docker servers (9.6 = oldest supported, 17 = recent).
set -euo pipefail
cd "$(dirname "$0")/.."
declare -A SERVERS=( ["9.6"]=55496 ["17"]=55417 )
cleanup() { for v in "${!SERVERS[@]}"; do docker rm -f "mamute-it-pg$v" >/dev/null 2>&1 || true; done; }
trap cleanup EXIT
for version in "${!SERVERS[@]}"; do
  port=${SERVERS[$version]}
  docker rm -f "mamute-it-pg$version" >/dev/null 2>&1 || true
  docker run -d --name "mamute-it-pg$version" -e POSTGRES_PASSWORD=mamute -p "127.0.0.1:$port:5432" "postgres:$version" >/dev/null
  until docker exec "mamute-it-pg$version" pg_isready -U postgres -h 127.0.0.1 >/dev/null 2>&1; do sleep 1; done
  sleep 2 # the image restarts once after init; pg_isready can answer during the first boot
  echo "== PostgreSQL $version on port $port"
  MAMUTE_TEST_PG_PORT=$port cargo test -p mamute-pg --test integration -- --ignored --skip embras
done
