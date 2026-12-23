"""Paso 1: lista de palabras por frecuencia, revisada con Hunspell. Necesita: pip install wordfreq phunspell"""
import os,re,phunspell,time
os.makedirs(os.path.join(os.path.dirname(os.path.abspath(__file__)),'salida'),exist_ok=True)
from wordfreq import get_frequency_dict
fd=get_frequency_dict('es',wordlist='best');ok=re.compile('^[a-záéíóúüñ]+$')
mx=phunspell.Phunspell('es_MX');es=phunspell.Phunspell('es_ES')
extra=set('we wey güey órale chido chida chidos chidas neta chale ándale híjole nomás ahorita chamba chela chelas cuate cuates celular computadora internet güeyes weyes naco chavo chava chavos pingüino'.split())
ws=[w for w in sorted(fd,key=lambda w:-fd[w]) if ok.match(w)][:120000]
t=time.time();out=[];rej=[]
def val(w): 
    try: return mx.lookup(w) or es.lookup(w)
    except Exception: return False
for w in ws:
    if len(w)==1 and w not in 'aeouy': continue
    if not re.search('[aeiouáéíóúy]',w): continue
    if w in extra or val(w): out.append((w,fd[w]))
    elif len(w)>2 and val(w.capitalize()): out.append((w.capitalize(),fd[w]))
    else: rej.append(w)
for w in extra:
    if w not in {x for x,_ in out}: out.append((w,1e-7))
open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'salida','palabras.tsv'),'w').write('\n'.join(f'{w}\t{f:.3g}' for w,f in out))
print(len(ws),len(out),round(time.time()-t),'s'); print('rechazadas',rej[:120]); print([w for w,_ in out if w[0].isupper()][:60])
S=sum(fd[w] for w in ws);print('cobertura',sum(f for _,f in out)/S)
