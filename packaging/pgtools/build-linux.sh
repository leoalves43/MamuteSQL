#!/usr/bin/env bash
# Builds pg_dump, pg_restore, psql and libpq from the official source, needing only OpenSSL 3
# and zlib at run time, so one build serves deb, rpm, AppImage and Arch.
# Usage: packaging/pgtools/build-linux.sh app/src-tauri/pgtools
set -euo pipefail

out=$(mkdir -p "$1" && cd "$1" && pwd)
. "$(dirname "$0")/version.env"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch_source() {
  local name="postgresql-$PG_VERSION.tar.bz2"
  curl -fsSL -o "$work/$name" "https://ftp.postgresql.org/pub/source/v$PG_VERSION/$name"
  echo "$PG_SOURCE_SHA256  $work/$name" | sha256sum -c -
  tar -xjf "$work/$name" -C "$work" --strip-components=1
}

build_tools() {
  cd "$work"
  ./configure --without-readline --without-icu --with-openssl --disable-rpath >/dev/null
  make -C src/backend generated-headers >/dev/null
  for dir in src/port src/common src/interfaces/libpq src/fe_utils src/bin/pg_dump src/bin/psql; do
    make -j"$(nproc)" -C "$dir" >/dev/null
  done
}

collect_tools() {
  cp src/bin/pg_dump/pg_dump src/bin/pg_dump/pg_restore src/bin/psql/psql "$out/"
  cp -L src/interfaces/libpq/libpq.so.5 "$out/"
  cp COPYRIGHT "$out/LICENSE-PostgreSQL.txt"
  strip "$out/pg_dump" "$out/pg_restore" "$out/psql" "$out/libpq.so.5"
  # The tools must load the libpq beside them, not the system's.
  patchelf --set-rpath '$ORIGIN' "$out/pg_dump" "$out/pg_restore" "$out/psql"
}

fetch_source
build_tools
collect_tools
