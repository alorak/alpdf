#!/usr/bin/env bash
# Builds the Android trial package into out/. Needs the Android SDK and NDK,
# which GitHub's Ubuntu machines have.
#
# The package is signed with a key that is thrown away: Android then asks to
# remove an older trial first. It allows inspecting the page over USB.
set -euo pipefail
cd "$(dirname "$0")/.."

export NDK_HOME="${NDK_HOME:-${ANDROID_NDK_LATEST_HOME:-$ANDROID_NDK_HOME}}"
export JAVA_HOME="${JAVA_HOME_21_X64:-$JAVA_HOME}"
trial='{"productName":"alpdf Deneme","identifier":"com.alorak.alpdf.deneme"}'

npx tauri android init --ci --skip-targets-install --config "$trial"

# The same drawing on the round and square icons of Android. "tauri icon" also
# rewrites the desktop icons, which scripts/icons.mjs makes better.
desktop=$(mktemp -d)
cp src-tauri/icons/* "$desktop"
npx tauri icon src-tauri/icons/icon.svg > /dev/null
rm -rf src-tauri/icons
mv "$desktop" src-tauri/icons

npx tauri android build --ci --apk --target aarch64 --features tauri/devtools --config "$trial"

mkdir -p out
unsigned=$(find src-tauri/gen/android/app/build/outputs/apk -name '*-unsigned.apk')
tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
key=$(mktemp -d)/trial.jks
keytool -genkeypair -keystore "$key" -storepass trial-key -alias trial -keyalg RSA \
  -keysize 2048 -validity 3650 -dname "CN=alpdf trial" 2> /dev/null
"$tools/zipalign" -P 16 -f 4 "$unsigned" out/aligned.apk
"$tools/apksigner" sign --ks "$key" --ks-pass pass:trial-key --out out/alpdf-deneme.apk out/aligned.apk
rm -f out/aligned.apk out/*.idsig "$key"
"$tools/apksigner" verify --verbose out/alpdf-deneme.apk
"$tools/aapt2" dump badging out/alpdf-deneme.apk | grep -E '^(package|minSdk|sdkVersion|targetSdk|uses-permission|native-code)'
ls -la out
