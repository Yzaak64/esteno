// Paso 2: asigna teclas a cada palabra y escribe idiomas/Español/palabras.tsv
const SALIDA=__dirname+'/salida/',R=__dirname+'/../';
const fs=require('fs'),M=require('./motor.js');
let L=fs.readFileSync(SALIDA+'palabras.tsv','utf8').split('\n').map(l=>l.split('\t')).map(([w,f])=>[w,+f]);
const seen=new Set();L=L.filter(([w])=>!seen.has(w)&&seen.add(w));
const d=M.construir(L.map(([w])=>[w]));const usados=new Map(),paso={};let sin=[],larga=0,cambian=0;const out=[];
// Los atajos ya publicados que siguen las reglas se conservan mientras no los necesite una palabra más usada. Los que llevan número se reparten de nuevo
const viejo=new Map(fs.existsSync(R+'idiomas/Español/palabras.tsv')?fs.readFileSync(R+'idiomas/Español/palabras.tsv','utf8').trim().split('\n').slice(1).map(l=>l.split('\t')).filter(([w,a])=>{const it=d.info.get(w);if(!it||/\d/.test(a))return false;const c=M.candidatos(it);return c.indexOf(a)>=0&&c.indexOf(a)<c.reglas}):[]);
const reservado=new Set([...viejo.values()].filter(M.cabe).map(M.conj));
for(const [w,f] of L){const it=d.info.get(w);
 for(const c of [it.med,it.full])if(M.cabe(c)&&!usados.has(M.conj(c)))usados.set(M.conj(c),w);
 const libre=c=>{if(!M.cabe(c)||c==='H')return false;const u=usados.get(M.conj(c)),o=d.seq.get(c);return(!u||u===w)&&(!o||o===w)};
 const cs=M.candidatos(it),v=viejo.get(w);
 const r=v&&libre(v)?v:cs.find(c=>libre(c)&&(usados.get(M.conj(c))===w||!reservado.has(M.conj(c))))||cs.find(libre);
 if(!r){sin.push(w);continue}if(v&&v!==r)cambian++;
 usados.set(M.conj(r),w);larga=Math.max(larga,r.length);paso[r.includes('H')?'con *':'sin *']=(paso[r.includes('H')?'con *':'sin *']||0)+1;out.push([w,r,f])}
console.log('atajos que cambian',cambian,[40,100,300,1000].map(n=>n+':'+out.slice(0,n).filter(([w,r])=>viejo.get(w)&&viejo.get(w)!==r).length).join(' '));
console.log('palabras',L.length,'con forma',out.length,'sin',sin.length,sin.slice(0,30),'max teclas',larga,paso);
const dic=M.construir(out);let S=0,q=0,a=0,b=0,mal=0,mej=[0,0,0];const rank={};
for(const [i,[w,r,f]] of out.entries()){const it=dic.info.get(w);S+=f;q+=f*(w.length+1);a+=f*(it.med.length+1);const m=Math.min(it.med.length,r.length)+1;b+=f*m;[100,300,1000].forEach((n,j)=>mej[j]+=f*(i<n?m:it.med.length+1));
 for(const [s,ac] of [[it.full,0],[it.med,0],[r,0],[r,1]]){const g=M.buscar(dic,s,ac);if(!g||g.w!==w){mal++;if(mal<15)console.log('MAL',w,s,ac,g)}}}
console.log('QWERTY',q/S,'sonidos',a/S,'100/300/1000',mej.map(x=>(x/S).toFixed(2)),'todo',b/S,'errores',mal);
for(const n of [100,1000,5000])console.log('atajo con * en primeras',n,out.slice(0,n).filter(x=>x[1].includes('H')).length);
const csv='texto\tatajo\tgolpes\n'+out.map(([w,r])=>w+'\t'+r).join('\n')+'\n';
{let u=0,n=0;for(const [w,,f] of out){const x=dic.info.get(w);if([x.med,x.full].some(k=>M.cabe(k)&&dic.set.get(M.conj(k))===w)){u+=f;n++}}console.log('completa toda junta:',n,'palabras,',(100*u/S).toFixed(1)+'% del uso')}
fs.writeFileSync(R+'idiomas/Español/palabras.tsv',csv);
fs.writeFileSync(SALIDA+'comparar.tsv',[...dic.info.values()].map(x=>[x.w,x.full,x.med,x.corta,[x.med,x.full].map(M.unicas).find(k=>M.cabe(k)&&dic.set.get(M.conj(k))===x.w)||'',M.tonica(x.w)].join('\t')).join('\n'));
