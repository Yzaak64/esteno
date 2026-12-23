# Esteno

Estenografía en español con un teclado normal, en cualquier programa de Linux. Escribes como suena o con atajos, y el programa pone la ortografía.

- Tres modos con las mismas teclas: **tecla por tecla**, **por sílabas** y **todo junto** (teclado NKRO).
- 78,093 palabras; cada una tiene un atajo de 10 teclas o menos.
- Perfiles por persona, atajos personales y un modo distinto para cada teclado.
- Usa todos los teclados conectados a la vez, en X11 y Wayland.
- Incluye una ventana de práctica con teoría y ejercicios (`esteno practicar`).

Estado: versión 0.5, en pruebas. Solo Linux x86_64 y solo español.

## Instalar

```sh
./empaquetar.sh
tar xzf esteno-0.5.0-linux.tar.gz
cd esteno-0.5.0
./instalar.sh
```

Para compilar necesitas [Rust](https://rustup.rs).

**Permiso:** el instalador da a tu usuario acceso para leer los teclados y crear uno virtual. Otros programas que abras también podrían leer lo que tecleas. `./desinstalar.sh` lo quita.

## Cómo funciona

Por qué cada tecla está donde está, por qué se omiten letras y cómo deducir cualquier palabra: [COMO-FUNCIONA.md](COMO-FUNCIONA.md). También está en el menú de Esteno.

## Usar

| Teclas | Qué hace |
|---|---|
| Meta+Ctrl+Alt | entrar y salir del steno |
| Meta+Ctrl+Shift | abrir o cerrar el menú |
| espacio | cerrar la palabra |
| `H` espacio | borrar la última palabra |
| `HH` espacio | descartar la palabra a medias |
| `Z` letras | deletrear |
| `[` iniciales | frase: `[ Q T` es "muchas gracias" |

Para escribir ñ y acentos con un teclado inglés, presiona "Activar ñ y acentos" en el menú.

## Mapa de teclas

```
Q:M  W:T  E:P  R:L  T:G  | Y:-ente U:-ción I:-p/b O:-l P:-d/t
A:S  S:K  D:D  F:R  G:N  | H:*  J:-r K:-n L:-k/g ;:-s ':-do
          X:B  C:A  V:O  B:I  N:E  M:U
```

F = `EW`, J = `AS`, CH = `WA`, Ñ = `GQ`, LL/Y = `RQ`, RR = `FQ`. Atajo: quita las vocales y las teclas repetidas.

## Código

| Archivo | Contenido |
|---|---|
| `src/motor.rs` | reglas de sonido y diccionario |
| `src/nucleo.rs` | qué hace cada tecla |
| `src/demonio.rs` | lectura de teclados y teclado virtual |
| `src/distribucion.rs` | distribuciones de teclado, ñ y acentos |
| `src/menu.rs` | ventana del menú |
| `src/practica.rs`, `src/lecciones.rs` | ventana de práctica y su teoría |
| `src/guia.rs` | muestra COMO-FUNCIONA.md en el programa |
| `src/config.rs` | preferencias y archivos |
| `datos/` | palabras y frases |
| `herramientas/` | generar el diccionario y probar en una máquina virtual |

`cargo test --release` ejecuta las pruebas. Las reglas están dos veces, en `src/motor.rs` y `herramientas/motor.js`: si cambias una, cambia la otra. Para regenerar el diccionario: `python3 herramientas/palabras.py` y luego `node herramientas/generar.js`.

## Datos

`datos/espanol.csv` se deriva de [wordfreq](https://github.com/rspeer/wordfreq) (datos CC BY-SA 4.0), filtrado con los diccionarios Hunspell es_MX y es_ES.
