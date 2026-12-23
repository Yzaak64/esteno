/* Motor del steno en español. Lo usan el generador del diccionario y el simulador. */
(function (root) {
'use strict';
// sonido -> tecla física (posición en teclado inglés). Mayúscula: inicio o vocal. Minúscula: final de sílaba.
const TECLA = {S:'A',T:'W',K:'S',P:'E',D:'D',R:'F',L:'R',N:'G',M:'Q',B:'X',G:'T',
  A:'C',O:'V',I:'B',E:'N',U:'M',
  r:'J',n:'K',k:'L',s:';',l:'O',p:'I',d:'P', '1':'U','2':'Y','3':"'"};
const DOBLE = {F:'PT',J:'SK',C:'TS',Y:'LM','Ñ':'NM',W:'RM'};
const FIN = [['SIONEs','1s'],['SIOn','1'],['EnTE','2'],['DO','3']];
const NOMFIN = {'1':'-ción','2':'-ente','3':'-do'};
const CODA = {R:'r',W:'r',N:'n',M:'n','Ñ':'n',S:'s',L:'l',Y:'l',D:'d',T:'d',K:'k',G:'k',J:'k',C:'k',P:'p',B:'p',F:'p'};
const CL = new Set(['PL','PR','BL','BR','KL','KR','GL','GR','FL','FR','TR','DR']);
const esV = c => 'AEIOU'.includes(c);

function sonidos(pal) {
  let w = pal.toLowerCase().replace(/[áéíóú]/g, c => 'aeiou'['áéíóú'.indexOf(c)]);
  w = w.replace(/^(mex|oax|tex)(?=ic|ac|as)/, m => m.replace('x', 'j')).replace(/^x(?=al)/, 'j');
  w = w.replace(/^ps/, 's').replace(/gu(?=[ei])/g, 'G').replace(/ü/g, 'u')
    .replace(/ch/g, 'C').replace(/ll/g, 'Y').replace(/rr/g, 'W').replace(/qu(?=[ei])/g, 'K')
    .replace(/sc(?=[ei])/g, 'S').replace(/c(?=[ei])/g, 'S').replace(/[ckq]/g, 'K')
    .replace(/g(?=[ei])/g, 'J').replace(/y(?=[aeiou])/g, 'Y').replace(/y/g, 'i').replace(/h/g, '')
    .replace(/^x/, 'S').replace(/x/g, 'KS').replace(/w/g, 'u').replace(/z/g, 'S').replace(/v/g, 'B').replace(/ñ/g, 'Ñ');
  return w.toUpperCase().replace(/([SPTBDGFMNKJ])\1/g, '$1');
}
// Devuelve unidades [{s: sonido visible, k: teclas}]
function unidades(pal) {
  const f = sonidos(pal), out = []; let i = 0, ini = true;
  for (const m of f.matchAll(/[AEIOU]+|[^AEIOU]+/g)) {
    const g = m[0];
    if (esV(g[0])) { for (const c of g) out.push(c); ini = false; continue; }
    let on = '', co = '';
    if (ini) on = g; else if (m.index + g.length === f.length) co = g;
    else { const k = CL.has(g.slice(-2)) ? 2 : 1; on = g.slice(-k); co = g.slice(0, -k); }
    for (const c of co) out.push(CODA[c] || c);
    for (const c of on) out.push(c);
    ini = false;
  }
  return out;
}
const conFinal = u => {
  const s = u.join('');
  for (const base of [s, null]) {
    if (base === null) break;
    const pl = s.endsWith('s') && !s.endsWith('SIONEs') ? 's' : '', x = pl ? s.slice(0, -1) : s;
    for (const [e, k] of FIN) if (x.endsWith(e) && x.length > e.length) return [...x.slice(0, -e.length), ...k, ...pl];
  }
  return u;
};
const teclas = u => u.map(c => (DOBLE[c] || c).split('').map(x => TECLA[x]).join('')).join('');
const unicas = s => [...new Set(s)].join('');
const conj = s => [...new Set(s)].sort().join('');
const normal = s => s.replace(/GG/g, 'GQ').replace(/RR/g, 'RQ').replace(/FF/g, 'FQ');

function construir(lineas) { // [[palabra, corta?]] en orden de uso
  const seq = new Map(), set = new Map(), info = new Map(), rango = new Map();
  for (const [w, corta] of lineas) {
    const u = unidades(w), uf = conFinal(u), full = teclas(u), med = teclas(uf);
    const n = rango.get(full) || 0; rango.set(full, n + 1);
    const m = n === 0 ? '' : n === 1 ? 'H' : 'H' + (n + 1);
    info.set(w, { w, u, uf, full: full + m, med: med + m, marca: m, corta });
    for (const k of [full + m, med + m]) if (!seq.has(k)) seq.set(k, w);
    // La palabra completa, toda junta: la gana la más usada
    for (const k of [med + m, full + m]) if (unicas(k).length <= 10 && !set.has(conj(k))) set.set(conj(k), w);
    if (corta && !set.has(conj(corta))) set.set(conj(corta), w);
  }
  return { seq, set, info };
}
function candidatos(it) {
  const u = it.uf, c = [], voc = u.map((x, i) => esV(x) ? i : -1).filter(i => i >= 0);
  const con = keep => unicas(teclas(u.filter((x, i) => !esV(x) || keep.includes(i))));
  const p = voc[0], q = voc[voc.length - 1];
  const b = [...new Set([con([]), con([p]), con([q]), con([p, q]), con(voc)])].filter(Boolean);
  const largas = b.map(x => x.length > 9 ? x.slice(0, 8) + x.slice(-1) : x);
  for (const m of ['', 'H', 'H2', 'H3', 'H4', 'H5', 'H6', 'H7', 'H8', 'H9']) for (const x of new Set([...b, ...largas])) c.push(x + m);
  for (let i = 2; i < 9; i++) for (let j = i + 1; j <= 9; j++) for (const x of largas) c.push(x.slice(0, 7) + 'H' + i + j);
  return c;
}
// Adivina la ortografía más simple de una secuencia que no está en el diccionario
const INV = Object.fromEntries(Object.entries(TECLA).map(([a, b]) => [b, a]));
function adivinar(s) {
  s = normal(s.replace(/H\d?$/, '')); let o = '', i = 0; if (!/[CVBNM]/.test(s)) return '';
  const D = { EW: 'f', AS: 'j', WA: 'ch', RQ: 'll', GQ: 'ñ', FQ: 'rr' };
  const L = { S: 's', T: 't', K: 'c', P: 'p', D: 'd', R: 'r', L: 'l', N: 'n', M: 'm', B: 'b', G: 'g', r: 'r', n: 'n', k: 'c', s: 's', l: 'l', p: 'p', d: 'd', '1': 'ción', '2': 'ente', '3': 'do' };
  while (i < s.length) {
    const d = D[s.slice(i, i + 2)]; if (d) { o += d; i += 2; continue; }
    const c = INV[s[i]], sig = INV[s[i + 1]]; if (!c) return '';
    if (esV(c)) o += c.toLowerCase();
    else if (c === 'K' && (sig === 'E' || sig === 'I')) o += 'qu';
    else if (c === 'G' && (sig === 'E' || sig === 'I')) o += 'gu';
    else o += L[c]; i++;
  }
  return o.replace(/n(?=[pb])/g, 'm').replace(/^rr/, 'r');
}
function buscar(dic, raw, acorde) {
  if (!raw) return null;
  if (acorde) { const w = dic.set.get(conj(raw)); return w ? { w, por: 'atajo' } : null; }
  const s = normal(raw);
  let w = dic.seq.get(s); if (w) return { w, por: 'sonido' };
  w = dic.set.get(conj(s)); if (w && dic.info.get(w).corta === unicas(s)) return { w, por: 'atajo' };
  w = adivinar(s); return w ? { w, por: 'deducida' } : null;
}
root.Motor = { TECLA, DOBLE, NOMFIN, sonidos, unidades, conFinal, teclas, unicas, conj, normal, construir, candidatos, adivinar, buscar, esV };
if (typeof module !== 'undefined') module.exports = root.Motor;
})(typeof self !== 'undefined' ? self : globalThis);
