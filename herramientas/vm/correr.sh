#!/usr/bin/env bash
# Prueba el programa en un Linux virtual con teclados falsos.
# Necesita: qemu-system-x86_64, busybox estático, cpio, gcc y un kernel con uinput incluido.
set -e
cd "$(dirname "$(readlink -f "$0")")"
BIN=../../target/release/esteno; KERNEL=${KERNEL:-/boot/vmlinuz}; BB=${BUSYBOX:-/bin/busybox}
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir -p $T/r/{bin,dev,proc,sys,tmp,run,root}
gcc -O1 -static -include signal.h prueba.c -o $T/r/bin/prueba
cp $BIN $BB $T/r/bin/
for l in $(ldd $BIN | grep -o '/[^ ]*'); do install -D "$l" "$T/r$l"; done
cat > $T/r/init <<'I'
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc p /proc; mount -t sysfs s /sys; mount -t devtmpfs d /dev
export HOME=/root XDG_RUNTIME_DIR=/run PATH=/bin
/bin/prueba 2>&1
poweroff -f
I
chmod +x $T/r/init; (cd $T/r && find . | cpio -o -H newc --quiet > ../i.cpio)
timeout 280 qemu-system-x86_64 -m 1500 -smp 2 -kernel "$KERNEL" -initrd $T/i.cpio -append "console=ttyS0 quiet panic=-1" -nographic -no-reboot > $T/log.txt 2>&1 || true
export LOG=$T/log.txt
python3 - <<'P'
import os,re
us={2:'1!',3:'2@',4:'3#',5:'4$',6:'5%',51:',<',52:'.>',53:'/?',57:'  ',39:';:',40:'\'"',26:'[{'}
for i,c in zip([*range(16,26),*range(30,39),*range(44,51)],'qwertyuiopasdfghjklzxcvbnm'): us[i]=c+c.upper()
ag=dict(zip([18,23,24,22,30,49],'éíóúáñ'))
for l in open(os.environ['LOG'],errors='replace'):
    l=l.strip()
    if l.startswith('@'):
        t,_,e=l[1:].partition('\t');m=set();o=''
        for x in e.split():
            c,v=map(int,x.split(':'))
            if v==1: 
                if c in(42,54,100,29,56,125,97): 
                    m.add(c); o+='' if c in(42,100) else f'<{c}+>'
                elif c==14:o=o[:-1]
                else:o+=ag.get(c,'?') if 100 in m else us.get(c,f'<{c}>')[42 in m]
            elif v==0 and c in(42,54,100,29,56,125,97): m.discard(c); o+='' if c in(42,100) else f'<{c}->'
        if t!='-':print(f'{t:52} {o!r}')
    elif re.search('virtual|latencia|FIN|estado|activo|^ok|esteno|panic',l):print('   ',l[:300])
P
