#!/bin/sh
# Paso final: calcula los atajos de los idiomas de tabla
cd "$(dirname "$0")/.." && for i in Inglés Python JavaScript; do cargo run -q --release -- atajos "$i" > /tmp/atajos.tsv && cp /tmp/atajos.tsv "idiomas/$i/palabras.tsv"; done
