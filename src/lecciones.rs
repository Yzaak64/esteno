//! Teoría de cada lección. Una línea "| TECLAS | sonido | nota" es una fila con teclas dibujadas.
pub enum Tipo { Silabas(&'static str), Palabras, Lista(&'static str), Final, Atajos(usize, usize), Deducir, Deletrear(&'static str), Comunes, Oraciones(&'static [&'static str]) }
pub struct Leccion { pub t: &'static str, pub nuevas: &'static str, pub combos: &'static [&'static str], pub tipo: Tipo, pub teoria: &'static str }
const fn l(t: &'static str, nuevas: &'static str, combos: &'static [&'static str], tipo: Tipo, teoria: &'static str) -> Leccion { Leccion { t, nuevas, combos, tipo, teoria } }

pub const LECCIONES: &[Leccion] = &[
l("Vocales", "CVBNM", &[], Tipo::Silabas("a o i e u ia ue ie ai au oi ei"),
"Elige arriba cómo presionar: tecla por tecla para empezar.
Los pulgares escriben las vocales, en la fila de abajo.
| C V | A, O | pulgar izquierdo
| B | I | cualquiera de los dos
| N M | E, U | pulgar derecho
Dos vocales seguidas se escriben tal cual: \"ue\" es M y luego N.
Cierra siempre con espacio."),
l("S, K, D, T", "ASDW", &[], Tipo::Palabras,
"La mano izquierda empieza la sílaba. Deja los dedos en A S D F.
| A | S | también C y Z: \"cena\", \"zona\"
| S | K | \"casa\", \"queso\", \"kilo\"
| D | D |
| W | T |
Regla principal: escribe como suena, no como se deletrea.
| S C A C | casa | K-A-S-A"),
l("P, R, L", "EFR", &[], Tipo::Palabras,
"| E | P |
| F | R |
| R | L |
Se combinan en orden:
| E F | pr |
| E R | pl |
| W F | tr |"),
l("N, M, B, G", "GQXT", &[], Tipo::Palabras,
"| G | N |
| Q | M |
| X | B | también V: \"vaca\"
| T | G suave | \"gato\", \"guitarra\"
La U de \"gue\" y \"gui\" no suena, así que no se escribe."),
l("F, J, CH", "", &["EW", "AS", "WA"], Tipo::Palabras,
"Estos sonidos usan dos teclas:
| E W | F | P + T
| A S | J | S + K; también \"ge\" y \"gi\"
| W A | CH | T + S, como suena"),
l("Ñ, LL, RR", "", &["GQ", "RQ", "FQ"], Tipo::Palabras,
"Agrega Q para hacer fuerte el sonido:
| G Q | Ñ | N fuerte
| R Q | LL, Y | L fuerte
| F Q | RR | R fuerte
Tecla por tecla también vale repetir: G G es Ñ. En los otros modos usa Q.
Al inicio de palabra, \"rosa\" lleva R sencilla."),
l("Finales N, S, R, L", "K;JO", &[], Tipo::Palabras,
"La mano derecha termina la sílaba, después de la vocal.
| K | -n | y -m: \"campo\"
| ; | -s | y -z; hace plurales
| J | -r | \"comer\"
| O | -l | \"sol\"
¿Inicio o final? Separa en sílabas. En \"pa-ra\" la R empieza sílaba (F); en \"par-te\" la termina (J)."),
l("Finales D, C, P", "PLI", &[], Tipo::Palabras,
"| P | -d, -t | \"verdad\"
| L | -c, -g, -j | \"doctor\", \"reloj\"
| I | -p, -b | \"apto\", \"obtener\"
La X suena \"ks\":
| N L A C Q N K | examen | ek-sa-men"),
l("Ortografía", "", &[], Tipo::Lista("hola hacer ahora zapato cerveza vivir quien guerra pingüino excelente hueso hoy también después niño lluvia ejemplo kilo"),
"Tú escribes sonidos; el programa pone la ortografía.
La H no se escribe y los acentos salen solos.
C, Z y S son S. B y V son B. Qu, C y K son K.
La Ü es una U normal."),
l("Con *", "H", &[], Tipo::Lista("casa caza esta está el él se sé tu tú hay ahí si sí"),
"Si dos palabras suenan igual, la más usada va normal y la otra lleva H (el *) al final.
| S C A C | casa |
| S C A C H | caza |
Una tercera palabra lleva H 3 y la cuarta H 4.
Al escribir: H sola y espacio borra la última palabra; H H a media palabra la descarta."),
l("Terminaciones", "UY'", &[], Tipo::Final,
"Tres finales muy comunes caben en una tecla:
| U | -ción, -sión | \"canción\"
| Y | -ente | \"gente\"; con M antes, -mente
| ' | -do | \"todo\", \"hablado\", \"cuando\"
El plural se hace con ; al final. La forma larga también funciona."),
l("Atajos 1", "", &[], Tipo::Atajos(0, 40),
"Aquí empiezas a ganar velocidad: quita las vocales y las teclas repetidas.
| S | que |
| S A | casa |
| W K X | también |
Si esas teclas ya dan otra palabra más usada, se agrega la primera vocal, la última, las dos, todas y al final el *.
Estas son las 40 palabras más usadas."),
l("Atajos 2", "", &[], Tipo::Atajos(40, 120),
"Mismas reglas, con las palabras 41 a 120. Intenta deducir el atajo antes de mirar.
Si no lo recuerdas, escribe la palabra completa como suena: siempre funciona tecla por tecla."),
l("Atajos 3", "", &[], Tipo::Atajos(120, 300),
"Palabras 121 a 300. Ningún atajo pasa de 10 teclas, así que todos se pueden presionar juntos con un teclado que lo permita."),
l("Deducir", "", &[], Tipo::Deducir,
"Palabras que no has practicado y sin teclas iluminadas:
1. Di la palabra en voz alta: quehacer.
2. Sepárala en sílabas: que-a-cer.
3. Cambia letras por sonidos: KE-A-SEr.
4. Inicio con la izquierda, vocal con el pulgar, final con la derecha.
| S N C A N J | quehacer |
\"Dame una pista\" enseña primero las sílabas y luego las teclas."),
l("Deletrear con Z", "", &[], Tipo::Deletrear("Kevin wifi Xbox hash pozole Zoé"),
"Para nombres o palabras que no están en el diccionario: Z y luego las letras normales de tu teclado. Cierra con espacio.
Después de una letra, ' le pone acento o la vuelve Ñ.
| Z E ' | é |
| Z N ' | ñ |"),
l("Frases con [", "", &[], Tipo::Comunes,
"Una frase completa se escribe con [ y el primer sonido de cada palabra, sin repetir teclas.
| [ Q T | muchas gracias | M, G
| [ E W | por favor | P, F
Si dos frases tienen las mismas iniciales, la segunda lleva H."),
l("Oraciones", "", &[], Tipo::Oraciones(&["hoy quiero aprender algo nuevo", "la casa de mi amigo está cerca", "no sé cuando va a llegar", "ella trabaja todos los días", "me gusta escribir muy rápido", "gracias por todo lo que haces", "el perro y el gato están en la calle"]),
"Junta todo. Usa el atajo si lo recuerdas; si no, la palabra completa. Las dos cuentan.
Al terminar verás tus palabras por minuto."),
];
