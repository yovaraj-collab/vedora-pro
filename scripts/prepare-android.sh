#!/usr/bin/env bash
# Create the Android project and add Vedora Pro's own files to it.
# Needs ANDROID_HOME and NDK_HOME. Run it once before `cargo tauri android build`.
set -euo pipefail
cd "$(dirname "$0")/../apps/desktop/src-tauri"

rm -rf gen/android
cargo tauri android init --ci
cp -R android/app/. gen/android/app/
cat android/build.append.gradle.kts >> gen/android/app/build.gradle.kts

# Template files Vedora Pro replaces or does not use.
res=gen/android/app/src/main/res
rm -rf "$res"/mipmap-*dpi "$res"/drawable "$res"/drawable-v24 "$res"/layout "$res"/values-night \
  "$res"/xml "$res"/values/themes.xml "$res"/values/colors.xml

# Optional release key: set VEDORA_KEYSTORE (path) and VEDORA_KEYSTORE_PASSWORD.
if [ -n "${VEDORA_KEYSTORE:-}" ]; then
  umask 077
  cat > gen/android/keystore.properties <<PROPS
storeFile=${VEDORA_KEYSTORE}
storePassword=${VEDORA_KEYSTORE_PASSWORD}
keyAlias=${VEDORA_KEY_ALIAS:-vedora}
keyPassword=${VEDORA_KEYSTORE_PASSWORD}
PROPS
fi
echo "Android project ready in apps/desktop/src-tauri/gen/android"
