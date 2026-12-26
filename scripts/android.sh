#!/usr/bin/env bash
# Builds an Android package into out/. Needs the Android SDK and NDK, which
# GitHub's Ubuntu machines have.
#
#   android.sh trial   alpdf-deneme.apk, to try on a phone. It has its own name
#                      and allows inspecting the page over USB.
#   android.sh play    alpdf-play.aab for Google Play, signed with the upload key
#                      in ANDROID_UPLOAD_KEY (base64) and ANDROID_UPLOAD_PASSWORD,
#                      and the same app as alpdf-play-test.apk.
#
# The .apk files are signed with a key that is thrown away: Android then asks to
# remove an older one first.
set -euo pipefail
cd "$(dirname "$0")/.."
kind=${1:?"trial or play"}

export NDK_HOME="${NDK_HOME:-${ANDROID_NDK_LATEST_HOME:-$ANDROID_NDK_HOME}}"
export JAVA_HOME="${JAVA_HOME_21_X64:-$JAVA_HOME}"
case $kind in
  trial)
    name=alpdf-deneme
    config='{"productName":"alpdf Deneme","identifier":"com.alorak.alpdf.deneme"}'
    build=(--apk --features tauri/devtools)
    ;;
  play)
    name=alpdf-play-test
    # Google Play wants a higher number for every upload, also of one version.
    config="{\"bundle\":{\"android\":{\"versionCode\":$((100000 + ${GITHUB_RUN_NUMBER:-0}))}}}"
    build=(--apk --aab)
    ;;
  *) echo "Unknown package: $kind"; exit 1 ;;
esac

npx tauri android init --ci --skip-targets-install --config "$config"

# The same drawing on the round and square icons of Android. "tauri icon" also
# rewrites the desktop icons, which scripts/icons.mjs makes better.
desktop=$(mktemp -d)
cp src-tauri/icons/* "$desktop"
npx tauri icon src-tauri/icons/icon.svg > /dev/null
rm -rf src-tauri/icons
mv "$desktop" src-tauri/icons

npx tauri android build --ci --target aarch64 "${build[@]}" --config "$config"

mkdir -p out
outputs=src-tauri/gen/android/app/build/outputs
tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
key=$(mktemp -d)/key.jks
trap 'rm -f "$key"' EXIT

keytool -genkeypair -keystore "$key" -storepass trial-key -alias trial -keyalg RSA \
  -keysize 2048 -validity 3650 -dname "CN=alpdf trial" 2> /dev/null
"$tools/zipalign" -P 16 -f 4 "$(find "$outputs/apk" -name '*-unsigned.apk')" out/aligned.apk
"$tools/apksigner" sign --ks "$key" --ks-pass pass:trial-key --out "out/$name.apk" out/aligned.apk
rm -f out/aligned.apk out/*.idsig "$key"
"$tools/apksigner" verify --verbose "out/$name.apk"
"$tools/aapt2" dump badging "out/$name.apk" | grep -E '^(package|minSdk|sdkVersion|targetSdk|uses-permission|native-code)'

# Google Play refuses libraries that do not load on phones with 16 KB pages.
libraries=$(mktemp -d)
unzip -q "out/$name.apk" 'lib/*' -d "$libraries"
readelf=$(ls "$NDK_HOME"/toolchains/llvm/prebuilt/*/bin/llvm-readelf)
find "$libraries" -name '*.so' | while read -r library; do
  "$readelf" -lW "$library" | awk -v name="$(basename "$library")" \
    '$1 == "LOAD" { n++; if ($NF !~ /^0x(4000|8000|10000)$/) bad = 1 } END { print name, (bad || !n) ? "is not ready for 16 KB pages" : "is ready for 16 KB pages"; exit bad || !n }'
done

if [[ $kind == play ]]; then
  bundle=$(find "$outputs/bundle" -name '*.aab')
  if [[ -n "${ANDROID_UPLOAD_KEY:-}" ]]; then
    base64 -d <<< "$ANDROID_UPLOAD_KEY" > "$key"
    jarsigner -keystore "$key" -storepass:env ANDROID_UPLOAD_PASSWORD \
      -signedjar out/alpdf-play.aab "$bundle" upload > /dev/null
    jarsigner -verify out/alpdf-play.aab | grep -q "jar verified"
    echo "alpdf-play.aab is signed"
  else
    cp "$bundle" out/alpdf-play-unsigned.aab
    echo "::warning::The ANDROID_UPLOAD_KEY secret is missing; Google Play does not accept this unsigned package."
  fi
fi
ls -la out
