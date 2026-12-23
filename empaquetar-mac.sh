#!/usr/bin/env bash
# Mac: compila para Intel y Apple Silicon y arma Esteno.app dentro de un .zip. Se ejecuta en una Mac.
set -euo pipefail
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); N="esteno-$V-mac"; P="target/$N"; A="$P/Esteno.app/Contents"
rustup target add aarch64-apple-darwin x86_64-apple-darwin
for t in aarch64 x86_64; do cargo build --release --target "$t-apple-darwin" --target-dir target; done
rm -rf "$P"; mkdir -p "$A/MacOS"
lipo -create -output "$A/MacOS/esteno" target/{aarch64,x86_64}-apple-darwin/release/esteno
sed "s/VERSION/$V/g" instalador/mac/Info.plist > "$A/Info.plist"
cp instalador/LEEME-mac.txt "$P/LEEME.txt"; cp COMO-FUNCIONA.md idiomas/*/LICENCIA-cmudict.txt "$P/"
codesign --force --sign - "$P/Esteno.app"
rm -f "$N.zip"; ditto -c -k --keepParent "$P" "$N.zip"; echo "Listo: $N.zip"
