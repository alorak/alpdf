#!/usr/bin/env bash
# Build options for a signed update. The Tauri CLI checks its signature against
# the key in the configuration, not against the one compiled into the app.
set -euo pipefail
jq -cn --arg version "$1" --arg key "${ALPDF_UPDATER_PUBKEY:?}" \
  '{version: $version, bundle: {createUpdaterArtifacts: true}, plugins: {updater: {pubkey: $key}}}'
