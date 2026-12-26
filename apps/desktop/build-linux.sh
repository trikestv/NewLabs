#!/bin/sh
# Compile l'exe Windows depuis Linux. Requis : mingw-w64, nsis, rustup target add x86_64-pc-windows-gnu
set -e
cd "$(dirname "$0")"
(cd ../.. && npm run build:app)
(cd src-tauri && cargo build --release --target x86_64-pc-windows-gnu --features tauri/custom-protocol)
SRC="$PWD/src-tauri/target/x86_64-pc-windows-gnu/release"; OUT="$PWD/../../release"; mkdir -p "$OUT"
makensis -V2 -NOCD -DSRC="$SRC" -DOUT="$OUT/NewLabs-Setup.exe" installer.nsi
P="$(mktemp -d)/NewLabs"; mkdir "$P"; cp "$SRC/newlabs.exe" "$P/NewLabs.exe"; cp "$SRC/WebView2Loader.dll" "$P/"; cp ../../LICENSES.md "$P/LICENSES.txt"
rm -f "$OUT/NewLabs-portable.zip"; (cd "$P/.." && python3 -m zipfile -c "$OUT/NewLabs-portable.zip" NewLabs)
ls -l "$OUT"
