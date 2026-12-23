// Reglas del esperanto: de la ortografía a las teclas. Escribe idiomas/Esperanto/palabras.tsv sin atajos;
// después herramientas/atajos.sh los asigna. La lista sale de herramientas/esperanto.py.
const fs = require('fs'), path = require('path'), R = path.join(__dirname, '..');
const INI = { p: 'E', t: 'W', k: 'S', s: 'A', d: 'D', r: 'F', l: 'R', g: 'T', n: 'G', m: 'Q', b: 'ES', f: 'EW', v: 'EQ', 'ĉ': 'WA', c: 'WS', 'ĝ': 'DT', j: 'RQ', 'ŝ': 'AD', z: 'AT', h: 'SD', 'ĥ': 'AS', 'ĵ': 'ADT', 'ŭ': 'FQ' };
const VOC = { a: 'C', o: 'V', e: 'N', i: 'B', u: 'M' };
// Finales: seis teclas; O (la l) suaviza: t->d, k->g, s->z, n->m, p->b
const FIN = { r: 'J', n: 'K', s: ';', l: 'O', t: 'P', k: 'L', d: 'PO', g: 'LO', z: ';O', m: 'KO', p: 'PL', b: 'PLO', f: 'J;', v: 'J;O', c: 'P;', 'ĝ': 'P;O', 'ĉ': 'P;L', 'ŝ': ';L', 'ĵ': ';LO', h: 'JL', 'ĥ': 'JL', j: 'B', 'ŭ': 'M' };
const [o, a, v, j] = ['U', 'Y', 'I', "'"];
const TER = { ojn: o + j + 'K', ajn: a + j + 'K', ujn: v + a + j + 'K', oj: o + j, aj: a + j, uj: v + a + j, on: o + 'K', an: a + 'K', en: o + a + 'K', un: v + a + 'K', as: v, is: v + j, os: v + o, us: v + o + j, o, a, e: o + a, i: j, u: v + a };
// Palabras que no se separan en raíz y terminación
const FIJAS = new Set(('la mi vi ni li ŝi ĝi ili oni si ci min vin nin lin ŝin ĝin ilin onin sin cin ke se ne de da al en je pri tra pro por per sen kun sub sur super ĝis dum ol tre jen jes nur plu tro ĉe ĉi ĉu do eĉ kaj sed aŭ nek for tuj jam ankaŭ ankoraŭ antaŭ apud ĉar ĉirkaŭ hodiaŭ hieraŭ morgaŭ baldaŭ kvazaŭ laŭ malgraŭ preskaŭ almenaŭ anstataŭ kontraŭ adiaŭ inter ekster krom post preter trans unu du tri kvar kvin ses sep ok naŭ dek cent mil nul ajn ju des ' +
  ['k', 't', '', 'ĉ', 'nen'].map(x => ['ie', 'ien', 'iel', 'iam', 'ial', 'iom', 'ies'].map(y => x + y).join(' ')).join(' ') + ' hej ho ha ve nu').split(' '));
const GRUPO = /^(?:[pbtdkgfv][lr]|s[ptkcmnlv][lrv]?|k[vn]|gv|ŝ[tplmnv]r?|.)$/, vocal = c => 'aeiou'.includes(c);
const { cabe } = require('./motor.js');
const corta = s => { const r = []; for (const c of s) { const n = r.length - 1; if (n >= 0 && !r[n].includes(c) && cabe(r[n] + c)) r[n] += c; else r.push(c); } return r; };
function silabas(c) {
  const p = c.map((x, i) => vocal(x) ? i : -1).filter(i => i >= 0); if (!p.length) return null;
  const b = [0];
  for (let i = 1; i < p.length; i++) { const d = p[i - 1] + 1, m = c.slice(d, p[i]); let k = m[0] === 'ŭ' || (m[0] === 'j' && m.length > 1) ? 1 : 0; while (k < m.length && !GRUPO.test(m.slice(k).join(''))) k++; b.push(d + k); }
  b.push(c.length);
  return p.map((q, i) => c.slice(b[i], q).map(x => INI[x]).join('') + VOC[c[q]] + c.slice(q + 1, b[i + 1]).map(x => FIN[x]).join(''));
}
function golpes(w) {
  const c = [...w]; if (!c.every(x => vocal(x) || INI[x])) return null;
  const op = [], t = FIJAS.has(w) ? null : Object.keys(TER).sort((x, y) => y.length - x.length).find(t => w.endsWith(t) && w.length > t.length);
  if (t) {
    const r = c.slice(0, -t.length), T = TER[t];
    if (!r.some(vocal)) op.push(corta(r.map(x => INI[x]).join('') + T));
    else for (let k = 0; k <= 3 && k < r.length && !(k && vocal(r[r.length - k])); k++) { // k consonantes pasan al golpe de la terminación
      const l = silabas(r.slice(0, r.length - k)).flatMap(corta), z = l[l.length - 1];
      if (k) l.push(...corta(r.slice(-k).map(x => INI[x]).join('') + T));
      else if (![...T].some(x => z.includes(x)) && cabe(z + T)) l[l.length - 1] = z + T; else l.push(...corta(T));
      op.push(l);
    }
  } else { const g = silabas(c); if (g) op.push(g.flatMap(corta)); }
  return op.sort((x, y) => x.length - y.length || x.join('').length - y.join('').length)[0] || null;
}
module.exports = { golpes, INI, FIN, VOC, TER };
if (require.main === module) {
  const L = fs.readFileSync(R + '/herramientas/salida/esperanto.txt', 'utf8').trim().split('\n'), f = L.map(w => [w, golpes(w)]).filter(x => x[1]);
  fs.writeFileSync(R + '/idiomas/Esperanto/palabras.tsv', 'texto\tatajo\tgolpes\n' + f.map(([w, g]) => `${w}\t\t${g.join('/')}`).join('\n') + '\n');
  console.log('Esperanto', f.length);
}
