"""Genera las palabras de Inglés, Python y JavaScript a partir de la pronunciación.
Necesita: pip install wordfreq cmudict phunspell. Después: herramientas/atajos.sh asigna los atajos."""
import os, re, sys
import cmudict, phunspell
from wordfreq import get_frequency_dict
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'idiomas')
INI = dict(S='A', Z='A', T='W', K='S', P='E', D='D', R='F', L='R', N='G', M='Q', B='ES', G='T',
           F='EW', V='EQ', HH='SD', CH='WS', SH='AD', TH='WD', DH='WD', JH='DT', ZH='DT', W='FQ', Y='RQ')
FIN = dict(R='J', N='K', K='L', S=';', Z=';', L='O', P='I', T='P', D="'", M='Y', NG='KY',
           B="I'", G="L'", V='IY', F='UI', TH='UP', DH='UP', SH='UL', CH='UJ', JH="U'", ZH="U'")
FIN.update(HH='', W='', Y='')
VOC = dict(AE='C', AA='V', AO='V', IH='B', EH='N', AH='M', UH='M', ER='MJ',
           EY='CN', IY='NB', AY='CB', OW='VM', UW='NM', AW='CM', OY='VB')
INICIOS = {tuple(x.split()) for x in ('P L|P R|B L|B R|K L|K R|G L|G R|F L|F R|T R|D R|TH R|SH R|S P|S T|S K|S M|S N|S L|S W|T W|K W|D W|HH W|'
           'S P R|S T R|S K R|S K W|S P L|K Y|P Y|B Y|F Y|M Y|V Y|HH Y|T Y|D Y|N Y|S K Y|S P Y|G W|TH W').split('|')}
def cabe(s):
    izq = sum(c in 'QWERTASDFGXCV' for c in set(s))
    return izq <= 5 and len(set(s)) - izq <= 5
def golpes(fon):
    f = [re.sub(r'\d', '', x) for x in fon]
    shun = ''
    m = re.search(r'(SH|ZH) AH N( Z)?$', ' '.join(f))
    if m and len(f) > (4 if m[2] else 3): shun = 'U' + (';' if m[2] else ''); f = f[:-(4 if m[2] else 3)]
    v = [i for i, x in enumerate(f) if x in VOC]
    if not v: return None
    out = []; ini = f[:v[0]]
    for n, i in enumerate(v):
        sig = v[n + 1] if n + 1 < len(v) else len(f)
        c = f[i + 1:sig]
        if n + 1 < len(v):
            k = len(c)
            for j in range(len(c) + 1):          # el inicio más largo posible va con la sílaba siguiente
                r = tuple(c[j:])
                if len(r) == 0 or (len(r) == 1 and r[0] != 'NG') or r in INICIOS: k = j; break
            co, sigini = c[:k], c[k:]
        else: co, sigini = c, []
        t = ' '.join(co).replace('NG K', 'N K').split()
        s = ''.join(INI[x] for x in ini) + VOC[f[i]]
        g = [s]
        for x in t + ([shun] if shun and n + 1 == len(v) else []):
            for tecla in (FIN.get(x, x)):
                if tecla in g[-1] or not cabe(g[-1] + tecla): g.append(tecla)   # una tecla repetida, o la sexta de una mano, empieza otro golpe
                else: g[-1] += tecla
        # un inicio con tecla repetida (raro) también se separa
        r = []
        for x in g:
            a = ''
            for y in x:
                if y in a: r.append(a); a = ''
                a += y
            r.append(a)
        out += r; ini = sigini
    return '/'.join(out)
def escribir(nombre, filas):
    with open(f'{R}/{nombre}/palabras.tsv', 'w') as f: f.write('texto\tatajo\tgolpes\n' + '\n'.join(f'{w}\t\t{g}' for w, g in filas) + '\n')
    print(nombre, len(filas))
CMU = cmudict.dict()
# Palabras cuya pronunciación más común no es la primera de la lista
for w, f in dict(read='R IY D', lead='L IY D', live='L IH V', our='AW R').items(): CMU[w] = [f.split()]
def ingles():
    fd = get_frequency_dict('en', wordlist='best'); us = phunspell.Phunspell('en_US')
    vistos, filas, S, cub = set(), [], 0, 0
    for w in sorted(fd, key=lambda w: -fd[w])[:90000]:
        if not re.fullmatch(r"[a-z]+('[a-z]+)?", w) or (len(w) == 1 and w not in 'ai'): continue
        S += fd[w]
        if w not in CMU: continue
        t = 'I' + w[1:] if w == 'i' or w.startswith("i'") else w
        if t == w:
            try:
                if not us.lookup(w):
                    if not us.lookup(w.capitalize()): continue
                    t = w.capitalize()
            except Exception: continue
        g = golpes(CMU[w][0])
        if g and t not in vistos: vistos.add(t); filas.append((t, g)); cub += fd[w]
    print('cobertura', round(cub / S * 100, 1)); escribir('Inglés', filas)
X = {k: v.split() for k, v in dict(deff='D EH F', elif_='EH L IH F', len='L EH N', str='S T AH R', int='IH N T', init='IH N IH T', async_='EY S IH NG K', await_='AH W EY T', args='AA R G Z',
     kwargs='K W AA R G Z', dict='D IH K T', tuple='T UW P AH L', enum='IY N AH M', json='JH EY S AH N', const='K AA N S T', var='V AA R', func='F AH NG K', param='P EH R AH M', bool='B UW L',
     lambda_='L AE M D AH', doc='D AA K', div='D IH V', html='HH T M AH L', url='Y UW AA R EH L', api='EY P IY AY', numpy='N AH M P AY', yield_='Y IY L D', tostring='T UW S T R IH NG', null='N AH L', nan='N AE N', pandas='P AE N D AH Z', os='OW EH S', sys='S IH S', re='R IY').items()}
def dicho(s):
    f = []
    for w in s.split(): f += X[w] if w in X else CMU[w][0]
    return golpes(f)
def codigo(nombre, lista):
    filas = []; vistos = set()
    for l in lista.strip('\n').split('\n'):
        t, d = l.split('~'); g = dicho(d); assert g and t not in vistos, l; vistos.add(t); filas.append((t, g))
    escribir(nombre, filas)
PY = """self.~self
return ~return
def ▮():~deff
if ~if
import ~import
for ~for
in ~in
from ~from
None~none
True~true
False~false
else:~else
elif ~elif_
print(▮)~print
len(▮)~len
not ~not
and ~and
or ~or
is ~is
class ▮:~class
range(▮)~range
str(▮)~str
int(▮)~int
with ~with
as ~as
try:~try
except ~except
raise ~raise
pass~pass
while ~while
break~break
continue~continue
lambda ~lambda_
yield ~yield_
assert ~assert
async ~async_
await ~await_
global ~global
finally:~finally
del ~delete
def __init__(self▮):~init
super().__init__(▮)~super
if __name__ == "__main__":~main
open(▮)~open
list(▮)~list
dict(▮)~dict
set(▮)~set
tuple(▮)~tuple
float(▮)~float
bool(▮)~bool
input(▮)~input
enumerate(▮)~enum
zip(▮)~zip
map(▮)~map
filter(▮)~filter
sorted(▮)~sorted
sum(▮)~sum
min(▮)~minimum
max(▮)~maximum
any(▮)~any
all(▮)~all
type(▮)~type
isinstance(▮)~instance
.append(▮)~append
.items()~items
.keys()~keys
.values()~values
.join(▮)~join
.split(▮)~split
.strip()~strip
.format(▮)~format
.replace(▮)~replace
.lower()~lower
.upper()~upper
.get(▮)~get
.pop(▮)~pop
.sort()~sort
.read()~read
.write(▮)~write
Exception~exception
ValueError~value error
TypeError~type error
KeyError~key error
*args~args
**kwargs~kwargs
f"▮"~form
\"\"\"▮\"\"\"~doc
import os~os
import sys~sys
import json~json
import re~re
import numpy as np~numpy
import pandas as pd~pandas
@property~property
@staticmethod~static
@dataclass~data class
 == ~equal
 != ~different
 += ~plus
 -= ~minus
 -> ~arrow
 >= ~greater
 <= ~less"""
JS = """const ~const
let ~let
return ~return
function ▮() {}~function
if (▮) {}~if
else {▮}~else
else if (▮) {}~else if
for (▮) {}~for
while (▮) {}~while
 => ~arrow
(▮) => {}~func
this.~this
new ~new
true~true
false~false
null~null
undefined~undefined
import ~import
export ~export
default ~default
from ~from
class ▮ {}~class
extends ~extends
constructor(▮) {}~constructor
super(▮)~super
async ~async_
await ~await_
try {▮}~try
catch (▮) {}~catch
finally {▮}~finally
throw new Error(▮)~throw
switch (▮) {}~switch
case ~case
break~break
continue~continue
typeof ~type
instanceof ~instance
of ~of
in ~in
var ~var
delete ~delete
console.log(▮)~log
console.error(▮)~error
document.~document
document.querySelector(▮)~query
document.getElementById(▮)~element
addEventListener(▮)~listener
window.~window
fetch(▮)~fetch
.then(▮)~then
.map(▮)~map
.filter(▮)~filter
.reduce(▮)~reduce
.forEach(▮)~each
.find(▮)~find
.includes(▮)~includes
.push(▮)~push
.pop()~pop
.slice(▮)~slice
.splice(▮)~splice
.join(▮)~join
.split(▮)~split
.replace(▮)~replace
.trim()~trim
.toString()~tostring
.length~length
.value~value
.innerHTML~html
.textContent~text
.classList.~class list
JSON.parse(▮)~parse
JSON.stringify(▮)~json
Object.keys(▮)~keys
Object.values(▮)~values
Object.entries(▮)~entries
Array.isArray(▮)~array
Math.~math
Math.floor(▮)~floor
Math.random()~random
Promise.all(▮)~promise
parseInt(▮)~int
parseFloat(▮)~float
Number(▮)~number
String(▮)~str
setTimeout(▮)~timeout
setInterval(▮)~interval
require(▮)~require
module.exports = ~module
`${▮}`~template
${▮}~dollar
 === ~equal
 !== ~different
 && ~and
 || ~or
 += ~plus
 -= ~minus
 >= ~greater
 <= ~less
 ?? ~question"""
if __name__ == '__main__':
    ingles(); codigo('Python', PY); codigo('JavaScript', JS)
    for w in "the a to too two of I you hello world think strength vision looking played hugged months university question sixth don't".split():
        print(w, golpes(CMU[w.lower()][0]), end=' | ')
