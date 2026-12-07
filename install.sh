#!/usr/bin/env bash
set -euo pipefail

REPO="${MTEAM_REPO:-TnZzZHlp/mteam-cli}"
BIN_NAME="mteam"
VERSION="${MTEAM_VERSION:-latest}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

log() {
  printf '[mteam-install] %s\n' "$*" >&2
}

err() {
  printf '[mteam-install] Error: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || err "Required command not found: $1"
}

detect_target() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Linux)
      case "$arch" in
        x86_64|amd64) echo "x86_64-unknown-linux-musl" ;;
        aarch64|arm64) echo "aarch64-unknown-linux-musl" ;;
        *) err "Unsupported Linux architecture: $arch" ;;
      esac
      ;;
    Darwin)
      case "$arch" in
        x86_64) echo "x86_64-apple-darwin" ;;
        arm64|aarch64) echo "aarch64-apple-darwin" ;;
        *) err "Unsupported macOS architecture: $arch" ;;
      esac
      ;;
    *)
      err "Unsupported OS: $os (use Windows release archive from GitHub Releases)"
      ;;
  esac
}

resolve_version() {
  if [ "$VERSION" != "latest" ]; then
    case "$VERSION" in
      v*) printf '%s\n' "$VERSION" ;;
      *) printf 'v%s\n' "$VERSION" ;;
    esac
    return
  fi

  local api_url="https://api.github.com/repos/${REPO}/releases/latest"
  local tag
  tag="$(curl -fsSL "$api_url" | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
  [ -n "$tag" ] || err "Failed to resolve latest release tag from ${api_url}"
  printf '%s\n' "$tag"
}

verify_checksum() {
  local archive_path="$1"
  local checksum_path="$2"
  local archive_name="$3"

  local expected actual
  expected="$(awk -v name="$archive_name" '$2 == name || $2 == "*"name {print $1; exit}' "$checksum_path")"
  if [ -z "$expected" ]; then
    log "Checksum entry for ${archive_name} not found, skipping verification."
    return 0
  fi

  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$archive_path" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$archive_path" | awk '{print $1}')"
  else
    log "Neither sha256sum nor shasum found, skipping checksum verification."
    return 0
  fi

  if [ "$expected" != "$actual" ]; then
    err "Checksum mismatch for ${archive_name}: expected ${expected}, got ${actual}"
  fi
  log "SHA256 checksum verified."
}

TMP_DIR=""

cleanup() {
  if [ -n "${TMP_DIR:-}" ] && [ -d "$TMP_DIR" ]; then
    rm -rf "$TMP_DIR"
  fi
}

main() {
  need_cmd curl
  need_cmd tar

  local target tag archive_name base_url
  target="$(detect_target)"
  tag="$(resolve_version)"
  archive_name="${BIN_NAME}-${tag}-${target}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${tag}"

  TMP_DIR="$(mktemp -d)"
  trap cleanup EXIT

  log "Downloading ${archive_name} (${tag})..."
  curl -fsSL "${base_url}/${archive_name}" -o "${TMP_DIR}/${archive_name}"

  if curl -fsSL "${base_url}/SHA256SUMS" -o "${TMP_DIR}/SHA256SUMS" 2>/dev/null; then
    verify_checksum "${TMP_DIR}/${archive_name}" "${TMP_DIR}/SHA256SUMS" "$archive_name"
  fi

  tar -xzf "${TMP_DIR}/${archive_name}" -C "$TMP_DIR"
  [ -f "${TMP_DIR}/${BIN_NAME}" ] || err "Binary '${BIN_NAME}' not found inside archive."

  mkdir -p "$INSTALL_DIR"
  install -m 755 "${TMP_DIR}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"

  log "Installed ${BIN_NAME} ${tag} to ${INSTALL_DIR}/${BIN_NAME}"

  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
      log "Note: ${INSTALL_DIR} is not in your PATH. Add it with:"
      log "  export PATH=\"${INSTALL_DIR}:\$PATH\""
      ;;
  esac
}

main "$@"
