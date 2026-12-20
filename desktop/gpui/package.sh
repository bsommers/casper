#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
VERSION="0.1.0"
BIN_NAME="casper-gpui"

OS_RAW="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH_RAW="$(uname -m)"

case "${OS_RAW}" in
  linux*)  OS_TAG="linux" ;;
  darwin*) OS_TAG="macos" ;;
  mingw*|msys*|cygwin*) OS_TAG="windows" ;;
  *)       OS_TAG="${OS_RAW}" ;;
esac

case "${ARCH_RAW}" in
  x86_64|amd64) ARCH_TAG="x86_64" ;;
  aarch64|arm64) ARCH_TAG="arm64" ;;
  *)            ARCH_TAG="${ARCH_RAW}" ;;
esac

cd "${SCRIPT_DIR}"

cargo build --release --locked

BIN_PATH="${SCRIPT_DIR}/target/release/${BIN_NAME}"
if [[ "${OS_TAG}" == "windows" ]]; then
  BIN_PATH="${BIN_PATH}.exe"
fi

file "${BIN_PATH}"
"${BIN_PATH}" --version
"${BIN_PATH}" --smoke

DIST_DIR="${SCRIPT_DIR}/target/dist"
STAGE_NAME="${BIN_NAME}-v${VERSION}-${ARCH_TAG}-${OS_TAG}"
STAGE_DIR="${DIST_DIR}/${STAGE_NAME}"
ARCHIVE_PATH="${DIST_DIR}/${STAGE_NAME}.tar.gz"

rm -rf "${STAGE_DIR}"
mkdir -p "${STAGE_DIR}/packaging"

cp "${BIN_PATH}" "${STAGE_DIR}/"
cp "${SCRIPT_DIR}/README.md" "${STAGE_DIR}/"
cp "${SCRIPT_DIR}/packaging/casper-gpui.desktop" "${STAGE_DIR}/packaging/"
cp "${SCRIPT_DIR}/packaging/Info.plist" "${STAGE_DIR}/packaging/"

ICON_SRC="${REPO_ROOT}/docs/brand/icon-512x512.png"
if [[ -f "${ICON_SRC}" ]]; then
  cp "${ICON_SRC}" "${STAGE_DIR}/casper.png"
fi

tar -C "${DIST_DIR}" -czf "${ARCHIVE_PATH}" "${STAGE_NAME}"

(
  cd "${DIST_DIR}"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "${STAGE_NAME}.tar.gz" > SHA256SUMS
  else
    shasum -a 256 "${STAGE_NAME}.tar.gz" > SHA256SUMS
  fi
)

echo "Packaged: ${ARCHIVE_PATH}"
cat "${DIST_DIR}/SHA256SUMS"
