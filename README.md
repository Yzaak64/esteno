# Esteno

**Estenografía en español con un teclado normal, en cualquier programa de Linux.** Escribes como suena,
por sílabas o con atajos, y Esteno pone la ortografía en Word, el navegador, la terminal o donde estés.
Incluye lecciones para aprender desde cero. Hecho en Rust con [egui](https://github.com/emilk/egui).

<a href="https://www.buymeacoffee.com/Yzaak64" target="_blank"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-green.png" alt="Buy Me A Coffee" height="60" width="217"></a>

> *English:* Spanish stenography for Linux using a regular keyboard. Type by sound, by syllable or with
> briefs in any application. Includes a built-in trainer.

---

## Contenido

- [Capturas de pantalla](#capturas-de-pantalla)
- [Qué puede hacer](#qué-puede-hacer)
- [Instalación](#instalación)
- [Primeros pasos](#primeros-pasos)
- [Cómo funciona el sistema](#cómo-funciona-el-sistema)
- [Tres maneras de presionar](#tres-maneras-de-presionar)
- [Teclas](#teclas)
- [Perfiles y atajos personales](#perfiles-y-atajos-personales)
- [Dónde se guarda todo](#dónde-se-guarda-todo)
- [Problemas comunes](#problemas-comunes)
- [Código](#código)
- [Hoja de ruta](#hoja-de-ruta)
- [Apoyar el proyecto](#apoyar-el-proyecto)
- [Agradecimientos](#agradecimientos)

## Capturas de pantalla

### Lecciones
<img src="docs/img/04_leccion_teclas.png" alt="Lección tecla por tecla" width="900">

Cada lección tiene teoría y práctica. El teclado ilumina la tecla que sigue y solo usa sonidos que ya aprendiste.

### Por sílabas
<img src="docs/img/03_leccion_silabas.png" alt="Lección con dos sílabas por golpe" width="900">

Las mismas teclas, presionadas en grupo. El `+` separa cada golpe.

### Cómo funciona y buscador

| Cómo funciona | ¿Cómo se escribe? |
|---|---|
| <img src="docs/img/02_como_funciona.png" alt="Explicación del sistema" width="440"> | <img src="docs/img/05_como_se_escribe.png" alt="Buscador de palabras" width="440"> |
| Por qué cada tecla está donde está y cómo deducir palabras. | Las teclas de cualquier palabra, sonido por sonido, en cada modo. |

### Escribir libre y probar teclado

| Escribir libre | Probar teclado |
|---|---|
| <img src="docs/img/06_escribir_libre.png" alt="Escritura libre" width="440"> | <img src="docs/img/07_probar_teclado.png" alt="Prueba de teclado" width="440"> |
| Funciona igual que en los demás programas. | Cuántas teclas detecta tu teclado y cuántas sílabas aguanta. |

### Menú
<img src="docs/img/01_menu.png" alt="Menú de Esteno" width="420">

Se abre con **Meta+Ctrl+Shift** desde cualquier programa.

## Qué puede hacer

- **Escribir en cualquier programa**, en X11 y Wayland. Copiar, pegar y los demás atajos funcionan igual.
- **78,093 palabras**, cada una con un atajo de 10 teclas o menos.
- **Tres modos con las mismas teclas:** tecla por tecla, por sílabas (de 1 a 4 por golpe) y todo junto.
- **Varios teclados a la vez**, cada uno con su propio modo. Puedes conectarlos y desconectarlos en cualquier momento.
- **Frases** en un golpe: `[ Q T` escribe "muchas gracias".
- **Perfiles** por persona, con sus propios atajos, palabras y avance.
- **Ñ y acentos** aunque tu teclado sea inglés.
- **Ventana de práctica** con 18 lecciones, buscador, escritura libre y prueba de teclado.
- **Todo queda en tu PC.** Esteno no se conecta a internet.

## Instalación

Solo Linux de 64 bits (x86_64). Probado en CachyOS con KDE Plasma; en otras distribuciones debería funcionar.

### Opción A: ya compilado (recomendada)

1. Ve a [**Releases**](../../releases/latest) y descarga `esteno-0.5.0-linux.tar.gz`.
2. Ejecuta:

```sh
tar xzf esteno-0.5.0-linux.tar.gz
./esteno-0.5.0/instalar.sh
```

### Opción B: compilar desde el código

Necesitas [Rust](https://rustup.rs) y un compilador de C (`base-devel` en Arch, `build-essential` en Debian y Ubuntu). En la carpeta del proyecto:

```sh
./empaquetar.sh
./target/esteno-0.5.0/instalar.sh
```

**Permiso de teclado:** para funcionar, el instalador da a tu usuario acceso para leer los teclados. Otros programas que
abras también podrían leer lo que tecleas. `./desinstalar.sh` quita ese permiso.

## Primeros pasos

1. **Abre el menú** con Meta+Ctrl+Shift.
2. **Activa la ñ:** si tu teclado es inglés, presiona **Activar ñ y acentos** y luego **Probar ñ y acentos**.
3. **Aprende:** lee **Cómo funciona** y empieza la lección "Vocales" en **Practicar**.
4. **Escribe:** abre cualquier programa y entra al steno con **Meta+Ctrl+Alt**. Prueba `S C A C` y espacio: "casa".
5. **Vuelve al teclado normal** con Meta+Ctrl+Alt.

## Cómo funciona el sistema

No escribes letras, escribes sonidos. La mano izquierda empieza la sílaba, los pulgares hacen la vocal y la derecha la termina.

```
Q:M  W:T  E:P  R:L  T:G  | Y:-ente U:-ción I:-p/b O:-l P:-d/t
A:S  S:K  D:D  F:R  G:N  | H:*  J:-r K:-n L:-k/g ;:-s ':-do
          X:B  C:A  V:O  B:I  N:E  M:U
```

Seis sonidos usan dos teclas: F = `E W`, J = `A S`, CH = `W A`, Ñ = `G Q`, LL/Y = `R Q`, RR = `F Q`.

| Palabra | Sonidos | Completa | Atajo |
|---|---|---|---|
| casa | KA-SA | `S C A C` | `S A` |
| trabajo | TRA-BA-JO | `W F C X C A S V` | `W F X A S` |
| ventana | BEn-TA-NA | `X N K W C G C` | `X K W G` |

El atajo quita las vocales y las teclas repetidas. La explicación completa está en [**COMO-FUNCIONA.md**](COMO-FUNCIONA.md).

## Tres maneras de presionar

| Modo | "casa" | Tu teclado debe detectar |
|---|---|---|
| Tecla por tecla | S, C, A, C y espacio | una tecla a la vez |
| Por sílabas | S C juntas, A C juntas y espacio | de 3 a 8 teclas, según las sílabas por golpe |
| Todo junto | S C A juntas, sin espacio | unas 10 teclas (NKRO) |

La ruta para ganar velocidad:

1. Tecla por tecla, mientras aprendes los sonidos y los atajos comunes.
2. Por sílabas, con tu teclado actual si lo permite.
3. Todo junto, con un teclado NKRO.
4. Atajos para las palabras largas o las que chocan.
5. Frases en un golpe.

## Teclas

| Teclas | Qué hace |
|---|---|
| Meta+Ctrl+Alt | entrar y salir del steno |
| Meta+Ctrl+Shift | abrir o cerrar el menú |
| espacio | cerrar la palabra |
| `H` espacio | borrar la última palabra |
| `HH` espacio | descartar la palabra a medias |
| `Z` y letras normales | deletrear un nombre o una palabra que no está |
| `[` e iniciales | escribir una frase |
| Shift con la primera tecla | Mayúscula inicial |
| Shift + espacio al cerrar | TODO EN MAYÚSCULAS |

Los números y signos se escriben como siempre.

## Perfiles y atajos personales

En el menú puedes crear un perfil con el nombre de cada persona. Cada uno guarda su configuración, palabras, frases, atajos y avance.

Un **atajo personal** escribe lo que tú quieras: un nombre, un correo o una frase. Si sus teclas ya escriben otra palabra, el menú te
avisa antes de guardarlo. Se guardan como texto sin cifrar, así que no pongas contraseñas.

## Dónde se guarda todo

| Ruta | Contenido |
|---|---|
| `~/.config/esteno/` | perfil Principal: configuración, palabras, frases, atajos y avance |
| `~/.config/esteno/perfiles/NOMBRE/` | lo mismo, para cada perfil |
| `~/.config/esteno/teclados.json` | máximo de teclas detectado en cada teclado |
| `~/.local/bin/esteno` | el programa |

Para llevar tus atajos a otra computadora, copia `~/.config/esteno`.

## Problemas comunes

| Síntoma | Qué hacer |
|---|---|
| La ñ sale como otra letra o símbolo | Presiona **Activar ñ y acentos**. Si ya lo hiciste, reinicia: KDE a veces guarda el cambio sin aplicarlo. |
| No detecta ningún teclado | Ejecuta otra vez `instalar.sh`, cierra tu sesión y vuelve a entrar. |
| Al presionar varias teclas falta una | Es un límite del teclado. Ábrelo en **Probar teclado** y baja las sílabas por golpe. |
| Sale una palabra parecida | Otra más usada tiene las mismas teclas. Mira la tuya en **¿Cómo se escribe?**. |
| Las lecciones marcan todo mal | Esteno está en modo steno. Sal con Meta+Ctrl+Alt antes de practicar. |
| No se abre solo en Hyprland o Sway | Agrega `~/.local/bin/esteno` a tus programas de inicio. |

Para revisar permisos y teclados: `~/.local/bin/esteno diagnostico`.

¿Encontraste un error o tienes una idea? Abre un [issue](../../issues).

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
| `src/config.rs` | perfiles, preferencias y archivos |
| `datos/` | palabras y frases |
| `herramientas/` | generar el diccionario y probar en una máquina virtual |

`cargo test --release` ejecuta las pruebas. Las reglas están dos veces, en `src/motor.rs` y `herramientas/motor.js`: si cambias una,
cambia la otra. Para regenerar el diccionario: `python3 herramientas/palabras.py` y luego `node herramientas/generar.js`.

## Hoja de ruta

- Otros idiomas, cada uno con su propio mapa de teclas y lecciones. Por ahora solo está el español.
- Modo para programar, empezando por Python y JavaScript.
- Muchas más frases de un golpe.
- Sugerencias de atajos según lo que más escribes.
- Versiones para Windows y macOS.

## Apoyar el proyecto

El mantenimiento y las nuevas mejoras se desarrollan con ayuda de **Claude** (la IA de Anthropic), lo que tiene un costo.
Una donación ayuda a mantener y actualizar el proyecto. ¡Gracias!

<a href="https://www.buymeacoffee.com/Yzaak64" target="_blank"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-green.png" alt="Buy Me A Coffee" height="60" width="217"></a>

## Agradecimientos

- [Plover](https://github.com/openstenoproject/plover), cuyas ideas y posiciones de teclas inspiraron parte del sistema.
- [wordfreq](https://github.com/rspeer/wordfreq): de ahí viene la lista de palabras de `datos/espanol.csv`, filtrada con los
  diccionarios Hunspell es_MX y es_ES. Esos datos conservan su licencia CC BY-SA 4.0.
