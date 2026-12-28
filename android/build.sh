#!/bin/sh
# Builds dist/tidelantern.apk with the Rust game compiled for each processor named in ABIS.
# Needs JDK 17+, python3, zip and: NDK (r27), BT (build-tools 35+), PLATFORM (folder with android.jar).
set -e
cd "$(dirname "$0")/.."
: "${NDK:?}" "${BT:?}" "${PLATFORM:?}"
ABIS="${ABIS:-arm64-v8a armeabi-v7a}"
KEY="${KEY:-$HOME/.tidelantern.keystore}"; PASS="${KEY_PASS:?}"
TC="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
O=target/apk; rm -rf "$O"; mkdir -p "$O/lib" "$O/gen" "$O/cls" "$O/assets" dist
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
for a in $ABIS; do
  case $a in
    arm64-v8a) t=aarch64-linux-android c=aarch64-linux-android26-clang;;
    armeabi-v7a) t=armv7-linux-androideabi c=armv7a-linux-androideabi26-clang;;
    x86_64) t=x86_64-linux-android c=x86_64-linux-android26-clang;;
  esac
  env "CARGO_TARGET_$(echo $t | tr a-z- A-Z_)_LINKER=$TC/$c" cargo build --release --lib --target $t
  mkdir -p "$O/lib/$a"; "$TC/llvm-strip" -o "$O/lib/$a/libtidelantern.so" "target/$t/release/libtidelantern.so"
done
python3 web/pack.py app
cp android/fonts/*.woff2 "$O/assets/"
"$BT/aapt2" compile --dir android/res -o "$O/res.zip"
"$BT/aapt2" link ${DEBUG:+--debug-mode} -o "$O/a.apk" -I "$PLATFORM/android.jar" --manifest android/AndroidManifest.xml -A "$O/assets" "$O/res.zip"
javac -nowarn --release 11 -cp "$PLATFORM/android.jar" -d "$O/cls" android/java/app/tidelantern/*.java
"$BT/d8" --release --min-api 26 --lib "$PLATFORM/android.jar" --output "$O" $(find "$O/cls" -name '*.class')
(cd "$O" && zip -q a.apk classes.dex && zip -q -0 -r a.apk lib)
"$BT/zipalign" -f -P 16 4 "$O/a.apk" "$O/b.apk"
[ -f "$KEY" ] || keytool -genkeypair -keystore "$KEY" -storepass "$PASS" -alias game -keyalg RSA -keysize 3072 -validity 12000 -dname "CN=Tidelantern"
"$BT/apksigner" sign --ks "$KEY" --ks-pass "pass:$PASS" --out dist/tidelantern.apk "$O/b.apk"
rm -f dist/tidelantern.apk.idsig
ls -la dist/tidelantern.apk
