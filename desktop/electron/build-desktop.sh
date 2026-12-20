#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${SCRIPT_DIR}"

TARGET="${1:-auto}"

node --test test/*.test.js

if [[ ! -d node_modules ]]; then
  if [[ -f package-lock.json ]]; then
    npm ci
  else
    npm install
  fi
fi

if [[ "${TARGET}" == "auto" ]]; then
  case "$(uname -s)" in
    Linux*)  TARGET="linux" ;;
    Darwin*) TARGET="mac" ;;
    MINGW*|MSYS*|CYGWIN*) TARGET="win" ;;
    *)
      echo "Unsupported platform: $(uname -s)" >&2
      exit 1
      ;;
  esac
fi

case "${TARGET}" in
  linux) npm run dist:linux ;;
  mac)   npm run dist:mac ;;
  win)   npm run dist:win ;;
  dir)   npm run pack ;;
  *)
    echo "Usage: $0 [auto|linux|mac|win|dir]" >&2
    exit 1
    ;;
esac

if [[ -d dist ]]; then
  if command -v sha256sum >/dev/null 2>&1; then
    HASH_CMD=(sha256sum)
  elif command -v shasum >/dev/null 2>&1; then
    HASH_CMD=(shasum -a 256)
  else
    echo "Neither sha256sum nor shasum found" >&2
    exit 1
  fi

  (
    cd dist
    rm -f SHA256SUMS
    artifacts=()
    while IFS= read -r f; do
      artifacts+=("${f}")
    done < <(find . -maxdepth 1 -type f ! -name 'SHA256SUMS' | sed 's|^\./||' | sort)
    if [[ "${#artifacts[@]}" -gt 0 ]]; then
      "${HASH_CMD[@]}" "${artifacts[@]}" > SHA256SUMS
    else
      : > SHA256SUMS
    fi
  )
fi
