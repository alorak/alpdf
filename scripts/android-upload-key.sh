#!/usr/bin/env bash
# Creates the key that signs uploads to Google Play and stores it in the secrets
# of the repository. Run it once on your own computer; it shows no secret.
set -euo pipefail
repo=alorak/alpdf
key="$HOME/.tauri/alpdf-play-upload.jks"

[[ ! -e "$key" ]] || { echo "$key zaten var, dokunulmadı."; exit 1; }
gh auth status > /dev/null 2>&1 || { echo "Önce GitHub'a giriş yap: gh auth login"; exit 1; }

read -rsp "Anahtar için yeni bir parola (en az 12 karakter): " UPLOAD_PASSWORD; echo
read -rsp "Aynı parola yeniden: " again; echo
[[ "$UPLOAD_PASSWORD" == "$again" ]] || { echo "Parolalar aynı değil."; exit 1; }
(( ${#UPLOAD_PASSWORD} >= 12 )) || { echo "Parola çok kısa."; exit 1; }
export UPLOAD_PASSWORD

mkdir -p "$(dirname "$key")"
umask 077
keytool -genkeypair -keystore "$key" -storetype PKCS12 -storepass:env UPLOAD_PASSWORD \
  -alias upload -keyalg RSA -keysize 4096 -validity 10950 -dname "CN=alpdf" 2> /dev/null
base64 < "$key" | gh secret set ANDROID_UPLOAD_KEY --repo "$repo"
printf %s "$UPLOAD_PASSWORD" | gh secret set ANDROID_UPLOAD_PASSWORD --repo "$repo"
echo "Tamam. $key dosyasını ve parolayı yedekle."
