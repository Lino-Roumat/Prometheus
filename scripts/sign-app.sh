#!/bin/bash
# Signs the phone app with the key it is published with, see "The phone app" in ARCHITECTURE.md.
# Usage: KEY=<the key file in base64> scripts/sign-app.sh <APK>. Needs the Android tools at ANDROID_HOME.
set -euo pipefail
# Phones only take updates that are signed with the same key as before. This is its fingerprint, which is no secret.
print="${PRINT:-6053e01ce482e7e088353ce76062a717fbd2b127133bd2afc62a8d02afe2a5d9}"

if [ -z "${KEY:-}" ]; then echo "Add the secret ANDROID_KEY first, see The phone app in ARCHITECTURE.md"; exit 1; fi
signer=$(printf '%s\n' "$ANDROID_HOME"/build-tools/*/apksigner | sort -V | tail -n 1)
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
(umask 077; base64 -d <<< "$KEY" > "$folder/key.p12") || { echo "The secret ANDROID_KEY is not complete. Copy the whole file"; exit 1; }
unset KEY

# the file itself is the secret, the password only opens it; Gradle signs an app for Android 10 and newer in this one way too
"$signer" sign --ks "$folder/key.p12" --ks-type PKCS12 --ks-key-alias prometheus --ks-pass pass:prometheus \
  --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled false --v4-signing-enabled false --out "$folder/signed.apk" "$1"
signed=$("$signer" verify --print-certs "$folder/signed.apk")
grep -qF "certificate SHA-256 digest: $print" <<< "$signed" || { echo "The secret ANDROID_KEY holds another key than before"; exit 1; }
# only the signature may differ from the app that was tried
holds() { unzip -lv "$1" | awk 'NF >= 8 { $1 = $2 = $3 = $4 = $5 = $6 = ""; print }' | sort; }
diff <(holds "$1") <(holds "$folder/signed.apk") || { echo "The signed app holds something else than the one that was tried"; exit 1; }
mv "$folder/signed.apk" "$1"
echo "Signed $1"
