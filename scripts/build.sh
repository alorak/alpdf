#!/usr/bin/env bash
# Builds the desktop packages. A version tag also signs them for the in-app
# updater when the update key is set. Extra arguments go to "tauri build".
set -euo pipefail
cd "$(dirname "$0")/.."
options=("$@")
if [[ "${GITHUB_REF:-}" == refs/tags/v* ]]; then
  version=$(node -p 'require("./package.json").version')
  [[ "$GITHUB_REF_NAME" == "v$version" ]] || { echo "Tag $GITHUB_REF_NAME does not match version $version"; exit 1; }
  if [[ -n "${ALPDF_UPDATER_PUBKEY:-}" ]]; then
    [[ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ]] || { echo "The TAURI_SIGNING_PRIVATE_KEY secret is missing"; exit 1; }
    options+=(--config "$(bash scripts/updater-config.sh "$version")")
  else
    echo "::warning::ALPDF_UPDATER_PUBKEY is not set; this release cannot update itself."
  fi
fi
npm run build -- "${options[@]}"
