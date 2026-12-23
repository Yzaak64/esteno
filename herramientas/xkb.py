import ctypes as C,ctypes.util
x=C.CDLL(ctypes.util.find_library('xkbcommon') or 'libxkbcommon.so.0')
for f in 'context_new keymap_new_from_names state_new compose_table_new_from_locale compose_state_new'.split(): getattr(x,'xkb_'+f).restype=C.c_void_p
class R(C.Structure): _fields_=[(k,C.c_char_p) for k in('rules','model','layout','variant','options')]
V={'us':('us',''),'us-altgr':('us','altgr-intl'),'us-intl':('us','intl'),'latam':('latam',''),'es':('es','')}
ctx=C.c_void_p(x.xkb_context_new(0));tab=C.c_void_p(x.xkb_compose_table_new_from_locale(ctx,b'en_US.UTF-8',0));print('compose',bool(tab.value))
for l in open('/tmp/eventos.tsv',encoding='utf8'):
    i,t,ev=l.rstrip('\n').split('\t');a,v=V[i]
    km=C.c_void_p(x.xkb_keymap_new_from_names(ctx,C.byref(R(b'evdev',b'pc105',a.encode(),v.encode(),b'')),0));st=C.c_void_p(x.xkb_state_new(km));cs=C.c_void_p(x.xkb_compose_state_new(tab,0));o=''
    for e in ev.split():
        k,d=map(int,e.split(':'))
        if d:
            s=x.xkb_state_key_get_one_sym(st,k+8);b=C.create_string_buffer(16)
            x.xkb_compose_state_feed(cs,s);q=x.xkb_compose_state_get_status(cs)
            if q==2: x.xkb_compose_state_get_utf8(cs,b,16);o+=b.value.decode();x.xkb_compose_state_reset(cs)
            elif q==0: x.xkb_state_key_get_utf8(st,k+8,b,16);o+=b.value.decode()
        x.xkb_state_update_key(st,k+8,d)
    print('BIEN' if o==t else 'DIFIERE',i,'' if o==t else o)
