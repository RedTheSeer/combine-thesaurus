#!/bin/bash
# Packs the Rust library, the word data and the little Java shell into a signed APK.
: "${KEY_PASS:?Set KEY_PASS to a password for key.jks. A new key is made if there is none.}"; export KEY_PASS
set -e; cd "$(dirname "$0")"; J=/usr/lib/android-sdk/platforms/android-23/android.jar
rm -rf out/cls; mkdir -p out/cls
cp data/words.bin app/assets/words.bin
cat LICENSE data/README.md licences/* > app/assets/licences.txt
javac -nowarn --release 8 -cp $J -d out/cls app/src/app/combine/*.java 2>&1 | grep -v -E 'Picked up|warning' || true
dalvik-exchange --dex --min-sdk-version=24 --output=out/classes.dex out/cls 2>&1 | grep -v 'Picked up' || true
aapt package -f -M app/AndroidManifest.xml -S app/res -A app/assets -I $J -0 bin -0 arsc -F out/a.apk
(cd app && zip -q ../out/a.apk lib/*/libcombine.so); (cd out && zip -q a.apk classes.dex)
zipalign -f -p 4 out/a.apk out/b.apk
[ -f key.jks ] || keytool -genkeypair -keystore key.jks -storepass "$KEY_PASS" -keypass "$KEY_PASS" -alias combine -keyalg RSA -keysize 2048 -validity 10950 -dname "CN=Combine Thesaurus" 2>/dev/null
apksigner sign --ks key.jks --ks-pass env:KEY_PASS --out "Combine-Thesaurus.apk" out/b.apk 2>&1 | grep -v 'Picked up' || true
rm -f Combine-Thesaurus.apk.idsig; ls -la Combine-Thesaurus.apk
