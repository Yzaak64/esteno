#!/bin/sh
# Paso final: calcula los atajos de los idiomas de tabla
# Sin la carpeta de idiomas de la persona: solo los del repositorio
export XDG_DATA_HOME=/tmp/esteno-sin-datos
cd "$(dirname "$0")/.." && for i in Inglés Python JavaScript Esperanto; do cargo run -q --release -- atajos "$i" > /tmp/atajos.tsv && cp /tmp/atajos.tsv "idiomas/$i/palabras.tsv"; done
