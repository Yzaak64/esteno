#!/usr/bin/env bash
# Linux: compila y arma esteno-VERSION-linux.tar.gz, listo para instalar.
# Con cargo-zigbuild instalado, el ejecutable también sirve en distribuciones antiguas.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); N="esteno-$V"; P="target/$N"
rm -rf "$P"
if command -v cargo-zigbuild >/dev/null && command -v zig >/dev/null; then C=(cargo zigbuild --target x86_64-unknown-linux-gnu.2.28); else C=(cargo build); fi
# Cargo dice dónde dejó el ejecutable: puede no ser ./target
B=$("${C[@]}" --release --message-format=json-render-diagnostics | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -1)
if [ ! -x "$B" ]; then echo "No encontré el ejecutable compilado: ${B:-sin ruta}"; exit 1; fi
mkdir -p "$P/fuente"
cp "$B" "$P/esteno"; find instalador -maxdepth 1 -type f ! -name "LEEME-*" -exec cp {} "$P/" \;
cp COMO-FUNCIONA.md idiomas/*/LICENCIA-cmudict.txt "$P/"
cp -r Cargo.toml Cargo.lock COMO-FUNCIONA.md src idiomas "$P/fuente/"
chmod +x "$P/"*.sh; tar czf "$N-linux.tar.gz" -C target "$N"
echo "Listo: $N-linux.tar.gz"; echo "Para instalar: ./$P/instalar.sh"
