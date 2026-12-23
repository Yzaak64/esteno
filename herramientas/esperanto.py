"""Lista de palabras del esperanto, de la más usada a la menos usada: herramientas/salida/esperanto.txt
Necesita: pip install spylls, y en una carpeta (primer argumento):
  eo.txt         FrequencyWords 2018, eo_full.txt (github.com/hermitdave/FrequencyWords, CC BY-SA 4.0)
  Esperanto.xml  github.com/christos-c/bible-corpus
  index.aff, index.dic  paquete de npm dictionary-eo; solo se usa para descartar lo que no es esperanto
Después: node herramientas/esperanto.js y sh herramientas/atajos.sh"""
import collections, functools, os, re, sys
from spylls.hunspell import Dictionary
E_ = sys.argv[1]; D = Dictionary.from_files(E_ + '/index')
@functools.lru_cache(None)
def ok(w):
    try: return D.lookup(w)
    except IndexError: return False
X = dict(zip(['cx', 'gx', 'hx', 'jx', 'sx', 'ux'], 'ĉĝĥĵŝŭ')); f = collections.Counter()
s = [l.split() for l in open(E_ + '/eo.txt', encoding='utf8')]; S = sum(int(n) for _, n in s)
t = ' '.join(re.findall(r'<seg[^>]*>(.*?)</seg>', open(E_ + '/Esperanto.xml', encoding='utf8').read(), re.S)).lower()
b = collections.Counter(re.findall('[a-zĉĝĥĵŝŭ]+', re.sub('[cghjsu]x', lambda m: X[m[0]], t))); B = sum(b.values())
for w, n in s: f[w] += .8 * int(n) / S
for w, n in b.items(): f[w] += .2 * n / B
F = {w: n for w, n in f.items() if re.fullmatch('[abcĉdefgĝhĥijĵklmnoprsŝtuŭvz]{2,}', w) and re.search('[aeiou]', w) and ok(w)}
# Todas las terminaciones de las raíces más usadas
FORMAS = {'o': ['o', 'oj', 'on', 'ojn'], 'a': ['a', 'aj', 'an', 'ajn', 'e'], 'i': ['i', 'as', 'is', 'os', 'us', 'u']}
V = [('ojn', 'o'), ('ajn', 'a'), ('oj', 'o'), ('aj', 'a'), ('on', 'o'), ('an', 'a'), ('as', 'i'), ('is', 'i'), ('os', 'i'), ('us', 'i'), ('o', 'o'), ('a', 'a'), ('i', 'i'), ('u', 'i'), ('e', 'a')]
FIJAS = set(re.findall('[a-zĉĝĥĵŝŭ]+', re.search(r"FIJAS = new Set\(\('([^']+)'", open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'esperanto.js'), encoding='utf8').read())[1]))
raiz = collections.Counter()
for w, n in F.items():
    if w in FIJAS or len(w) < 4: continue
    c = next(((w[:-len(t)], c) for t, c in V if w.endswith(t)), None)
    if c and len(c[0]) > 1 and re.search('[aeiou]', c[0]): raiz[c] += n
for (r, c), n in raiz.most_common(11000):
    for t in FORMAS[c]:
        if r + t not in F and ok(r + t): F[r + t] = n * 1e-3
for w in 'nul klavo klavoj klavaro klavaron komputilo komputilon'.split(): F.setdefault(w, 1e-6)
L = sorted(F, key=lambda w: (-F[w], w))[:60000]
os.makedirs(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'salida'), exist_ok=True)
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'salida', 'esperanto.txt'), 'w', encoding='utf8').write('\n'.join(L) + '\n'); print(len(L))
