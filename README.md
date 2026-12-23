# Esteno

**Estenografía con un teclado normal, en cualquier programa.** Escribes como suena, por sílabas o con atajos,
y Esteno pone la ortografía en Word, el navegador, la terminal o donde estés. En español, inglés, esperanto, Python y JavaScript,
para Linux, Windows y Mac.
Incluye lecciones para aprender desde cero. Hecho en Rust con [egui](https://github.com/emilk/egui).

<a href="https://www.buymeacoffee.com/Yzaak64" target="_blank"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-green.png" alt="Buy Me A Coffee" height="60" width="217"></a>

> *English:* stenography for Linux, Windows and macOS using a regular keyboard. Type Spanish, English or code
> by sound, by syllable or with briefs in any application. Includes a built-in trainer (interface in Spanish).

---

## Contenido

- [Capturas de pantalla](#capturas-de-pantalla)
- [Qué puede hacer](#qué-puede-hacer)
- [Instalación](#instalación)
- [Primeros pasos](#primeros-pasos)
- [Cómo funciona el sistema](#cómo-funciona-el-sistema)
- [Tres maneras de presionar](#tres-maneras-de-presionar)
- [Teclas](#teclas)
- [Idiomas](#idiomas)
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

### Otros idiomas

| Inglés | Python |
|---|---|
| <img src="docs/img/08_ingles.png" alt="Lección de inglés" width="440"> | <img src="docs/img/09_python.png" alt="Código en Python" width="440"> |
| Su propio mapa de teclas, lecciones y guía. | Palabras y fragmentos listos, con el cursor donde sigue escribir. |

**Esperanto**, con el significado de cada palabra:

<img src="docs/img/10_esperanto.png" alt="Lección de esperanto" width="900">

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

- **Escribir en cualquier programa**, en Linux (X11 y Wayland), Windows y Mac. Copiar, pegar y los demás atajos funcionan igual.
- **Cinco idiomas:** español (78,094 palabras), inglés (48,879), esperanto (60,000, con significados en español), Python y JavaScript. Cada uno con su teclado, lecciones y guía.
- **Idiomas propios:** copia uno y cambia su teclado, palabras, lecciones o guía.
- **Atajos** para todas las palabras, en un solo acorde y con un dedo por tecla.
- **Tres modos con las mismas teclas:** tecla por tecla, por sílabas (de 1 a 4 por golpe) y todo junto.
- **Varios teclados a la vez**, cada uno con su propio modo (en Linux). Puedes conectarlos y desconectarlos en cualquier momento.
- **Frases** en un golpe: `[ Q T` escribe "muchas gracias".
- **Perfiles** por persona, con sus propios atajos, palabras y avance.
- **Ñ y acentos** aunque tu teclado sea inglés.
- **Ventana de práctica** con lecciones, buscador, escritura libre y prueba de teclado.
- **Todo queda en tu PC.** Esteno no se conecta a internet.

## Instalación

Descarga el archivo de tu sistema en [**Releases**](../../releases/latest).

| Sistema | Archivo | Estado |
|---|---|---|
| Linux de 64 bits | `esteno-0.12.0-linux.tar.gz` | probado en CachyOS con KDE Plasma |
| Windows de 64 bits | `esteno-0.12.0-windows.zip` | nuevo; probado solo con Wine |
| Mac (Intel y Apple Silicon) | `esteno-0.12.0-mac.zip` | experimental; sin probar en una Mac |

### Linux

```sh
tar xzf esteno-0.12.0-linux.tar.gz
./esteno-0.12.0/instalar.sh
```

### Windows

Descomprime, pon `esteno.exe` en una carpeta fija y ábrelo. Queda como icono junto al reloj. Si Windows avisa que no conoce la
aplicación: **Más información → Ejecutar de todas formas**.

### Mac

Mueve `Esteno.app` a Aplicaciones y ábrela. La primera vez, permítela en **Ajustes → Privacidad y seguridad → Abrir de todos modos**, y
activa Esteno en **Accesibilidad** y **Monitoreo de entrada**.

### Compilar desde el código

Necesitas [Rust](https://rustup.rs) y, en Linux, un compilador de C (`base-devel` en Arch, `build-essential` en Debian y Ubuntu).

| Sistema | Comando |
|---|---|
| Linux | `./empaquetar.sh` |
| Windows | `./empaquetar-windows.ps1` |
| Mac | `./empaquetar-mac.sh` |

Al subir una etiqueta como `v0.12.0`, GitHub compila los tres y los publica en Releases (`.github/workflows/versiones.yml`).

**Permiso de teclado en Linux:** para funcionar, el instalador da a tu usuario acceso para leer los teclados. Otros programas que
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
          X:E  C:A  V:O  B:I  N:E  M:U
```

Siete sonidos usan dos teclas: B = `E S`, F = `E W`, J = `A S`, CH = `W A`, Ñ = `G Q`, LL/Y = `R Q`, RR = `F Q`.

| Palabra | Sonidos | Completa | Atajo |
|---|---|---|---|
| casa | KA-SA | `S C A C` | `S A` |
| trabajo | TRA-BA-JO | `W F C E S C A S V` | `W F E S` |
| ventana | BEn-TA-NA | `E S N K W C G C` | `E S K W G` |

El atajo quita las vocales y las teclas repetidas, y siempre cabe en un acorde: una tecla por pulgar y hasta cuatro más por mano. La explicación completa está en [**COMO-FUNCIONA.md**](COMO-FUNCIONA.md).

## Tres maneras de presionar

| Modo | "casa" | Tu teclado debe detectar |
|---|---|---|
| Tecla por tecla | S, C, A, C y espacio | una tecla a la vez |
| Por sílabas | S C juntas, A C juntas y espacio | de 3 a 6 teclas, según las sílabas por golpe |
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
| Meta+Ctrl+Alt | entrar y salir del steno (Win+Ctrl+Alt, Cmd+Ctrl+Option en Mac) |
| Meta+Ctrl+Shift | abrir o cerrar el menú |
| espacio | cerrar la palabra |
| `H` espacio | borrar la última palabra |
| `HH` espacio | descartar la palabra a medias |
| `~` texto `~` | escribir tal cual, tecla por tecla: números largos, nombres, correos |
| `]` | cerrar sin espacio y unir lo que sigue; dos veces, todo pegado hasta otra `]` |
| `[` e iniciales | escribir una frase |
| Shift con la primera tecla | Mayúscula inicial |
| Shift + espacio al cerrar | TODO EN MAYÚSCULAS |

Los números y signos se escriben como siempre. Junto a letras, un número es la vocal fuerte de la palabra: `1 2 3 4 5` = a e i o u, o en espejo `0 9 8 7 6`.

## Idiomas

Se eligen en el menú o en la ventana de práctica, y cada perfil recuerda el suyo. Al cambiar de idioma cambian el teclado en pantalla,
las lecciones, la guía y el diccionario. Los sonidos iguales están siempre en las mismas teclas.

| Idioma | Ejemplo | Sale |
|---|---|---|
| Español | `S C A C` | casa |
| Inglés | `W D B K L` | think |
| Esperanto | `E W F K U` | patrino (madre) |
| Python | `D N U I` | `def ():` con el cursor antes del paréntesis |
| JavaScript | `R V L '` | `console.log()` con el cursor dentro |

**Crear el tuyo:** en el menú, **Copiar idioma para editarlo** crea una carpeta con cuatro archivos:

| Archivo | Contenido |
|---|---|
| `idioma.json` | sonido de cada tecla, sonidos de varias teclas y lecciones |
| `palabras.tsv` | palabra, atajo y teclas por sílaba separadas con `/` |
| `frases.txt` | una frase por línea |
| `guia.md` | la explicación que se ve en "Cómo funciona" |

Con `"reglas": "tabla"` cada palabra usa las teclas de `palabras.tsv`. Con `"reglas": "español"` se calculan del sonido en español.

## Perfiles y atajos personales

En el menú puedes crear un perfil con el nombre de cada persona. Cada uno guarda su configuración, palabras, frases, atajos y avance.

Un **atajo personal** escribe lo que tú quieras: un nombre, un correo o una frase. Si sus teclas ya escriben otra palabra, el menú te
avisa antes de guardarlo. Se guardan como texto sin cifrar, así que no pongas contraseñas.

## Dónde se guarda todo

En Linux. En Windows todo está en `%APPDATA%\Esteno`, y en Mac en `~/Library/Application Support/Esteno`.

| Ruta | Contenido |
|---|---|
| `~/.config/esteno/` | perfil Principal: configuración, palabras, frases, atajos y avance |
| `~/.config/esteno/perfiles/NOMBRE/` | lo mismo, para cada perfil |
| `~/.config/esteno/teclados.json` | máximo de teclas detectado en cada teclado |
| `~/.local/share/esteno/idiomas/` | los cinco idiomas y los tuyos, para editarlos |
| `~/.local/bin/esteno` | el programa |

Para llevar tus atajos a otra computadora, copia `~/.config/esteno`.

## Problemas comunes

| Síntoma | Qué hacer |
|---|---|
| La ñ sale como otra letra o símbolo | Presiona **Activar ñ y acentos**. Si ya lo hiciste, reinicia: KDE a veces guarda el cambio sin aplicarlo. |
| No detecta ningún teclado | Ejecuta otra vez `instalar.sh`, cierra tu sesión y vuelve a entrar. |
| Al presionar varias teclas falta una | Es un límite del teclado. Ábrelo en **Probar teclado** y baja las sílabas por golpe. |
| Sale una palabra parecida | Otra más usada tiene las mismas teclas. Mira la tuya en **¿Cómo se escribe?**. |
| En Windows no escribe en una ventana | Si ese programa está abierto como administrador, abre Esteno igual. |
| En Mac no responde | Revisa los dos permisos, cierra Esteno y ábrelo otra vez. |
| Las lecciones marcan todo mal | Esteno está en modo steno. Sal con Meta+Ctrl+Alt antes de practicar. |
| No se abre solo en Hyprland o Sway | Agrega `~/.local/bin/esteno` a tus programas de inicio. |

Para revisar permisos y teclados: `~/.local/bin/esteno diagnostico`.

¿Encontraste un error o tienes una idea? Abre un [issue](../../issues).

## Código

| Archivo | Contenido |
|---|---|
| `src/motor.rs` | reglas de sonido y diccionario |
| `src/nucleo.rs` | qué hace cada tecla |
| `src/demonio.rs`, `src/windows.rs`, `src/mac.rs` | captura y escritura en cada sistema |
| `src/central.rs`, `src/ipc.rs` | parte común de Windows y Mac, y comunicación con el menú |
| `src/idioma.rs` | carga los paquetes de idioma |
| `src/distribucion.rs` | distribuciones de teclado, ñ y acentos |
| `src/menu.rs` | ventana del menú |
| `src/practica.rs` | ventana de práctica |
| `src/guia.rs` | muestra la guía del idioma |
| `src/config.rs` | perfiles, preferencias y archivos |
| `idiomas/` | teclado, lecciones, guía, palabras y frases de cada idioma |
| `herramientas/` | generar el diccionario y probar en una máquina virtual |

`cargo test --release` ejecuta las pruebas. Las reglas del español están dos veces, en `src/motor.rs` y `herramientas/motor.js`: si cambias una,
cambia la otra. Para regenerar el español: `python3 herramientas/palabras.py` y
`node herramientas/generar.js`. Los demás: `python3 herramientas/ingles.py` y `herramientas/atajos.sh`.

## Hoja de ruta

- Más idiomas y lenguajes de programación.
- Probar a fondo Windows y Mac.
- Muchas más frases de un golpe.
- Sugerencias de atajos según lo que más escribes.

## Apoyar el proyecto

El mantenimiento y las nuevas mejoras se desarrollan con ayuda de **Claude** (la IA de Anthropic), lo que tiene un costo.
Una donación ayuda a mantener y actualizar el proyecto. ¡Gracias!

<a href="https://www.buymeacoffee.com/Yzaak64" target="_blank"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-green.png" alt="Buy Me A Coffee" height="60" width="217"></a>

## Agradecimientos

- [Plover](https://github.com/openstenoproject/plover), cuyas ideas y posiciones de teclas inspiraron parte del sistema.
- [wordfreq](https://github.com/rspeer/wordfreq): de ahí vienen las listas de palabras de `idiomas/`, filtradas con los
  diccionarios Hunspell es_MX, es_ES y en_US. Esos datos conservan su licencia CC BY-SA 4.0.
- [CMUdict](https://github.com/cmusphinx/cmudict), de Carnegie Mellon University: la pronunciación del inglés. Copyright (C) 1993-2015
  Carnegie Mellon University, licencia BSD de 2 cláusulas.
- [FrequencyWords](https://github.com/hermitdave/FrequencyWords), CC BY-SA 4.0, y [bible-corpus](https://github.com/christos-c/bible-corpus): las palabras más usadas del esperanto.

## Licencia y contacto

El código se distribuye con la licencia [GPL-3.0](LICENSE). Las listas de palabras conservan las suyas, indicadas arriba.

Contacto: daniel32472487@gmail.com
