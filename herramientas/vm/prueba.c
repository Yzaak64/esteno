#include <linux/uinput.h>
#include <linux/input.h>
#include <fcntl.h>
#include <unistd.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <sys/ioctl.h>
#include <sys/wait.h>
#include <time.h>
static int nuevo(const char*n){int f=open("/dev/uinput",O_WRONLY);ioctl(f,UI_SET_EVBIT,EV_KEY);ioctl(f,UI_SET_EVBIT,EV_LED);ioctl(f,UI_SET_LEDBIT,LED_CAPSL);for(int i=1;i<200;i++)ioctl(f,UI_SET_KEYBIT,i);struct uinput_setup s={0};strcpy(s.name,n);s.id.bustype=3;ioctl(f,UI_DEV_SETUP,&s);ioctl(f,UI_DEV_CREATE);return f;}
static void em(int f,int t,int c,int v){struct input_event e={0};e.type=t;e.code=c;e.value=v;write(f,&e,sizeof e);}
static void k(int f,int c,int v){em(f,EV_KEY,c,v);em(f,EV_SYN,0,0);usleep(4000);}
static int code(char c){const char*a="qwertyuiop[]",*b="asdfghjkl;'",*d="zxcvbnm,./";char*p;if(c==' ')return 57;if((p=strchr(a,c)))return 16+(p-a);if((p=strchr(b,c)))return 30+(p-b);if((p=strchr(d,c)))return 44+(p-d);if(c=='0')return 11;return c-'1'+2;}
static void tx(int f,const char*s){for(;*s;s++){k(f,code(*s),1);k(f,code(*s),0);}}
static void combo(int f,int a,int b,int c){k(f,a,1);k(f,b,1);k(f,c,1);k(f,a,0);k(f,b,0);k(f,c,0);usleep(900000);}
static int busca(const char*n){char p[64],b[128];for(int i=0;i<40;i++){sprintf(p,"/dev/input/event%d",i);int f=open(p,O_RDONLY|O_NONBLOCK);if(f<0)continue;ioctl(f,EVIOCGNAME(128),b);if(!strcmp(b,n))return f;close(f);}return -1;}
static void lee(int f,const char*t){usleep(700000);printf("@%s\t",t);struct input_event e;while(read(f,&e,sizeof e)==sizeof e)if(e.type==EV_KEY)printf("%d:%d ",e.code,e.value);printf("\n");fflush(stdout);}
int main(){int a=nuevo("Laptop");sleep(1);int p=fork();if(!p){execl("/bin/esteno","esteno",(char*)0);_exit(9);}sleep(6);int v=busca("Esteno teclado virtual"),oa=busca("Laptop");printf("virtual %d\n",v);
tx(a,"abc");lee(v,"normal, virtual callado");lee(oa,"normal, laptop directo");
combo(a,125,29,56);lee(v,"-");lee(oa,"-");
tx(a,"scac wckxbnk ");lee(v,"casa también");lee(oa,"laptop tomado, otros no leen");
int b=nuevo("Externo");sleep(3);tx(b,"gbgqv ");lee(v,"externo conectado despues: niño");tx(a,"[qt ");lee(v,"laptop sigue: muchas gracias");
k(a,29,1);k(a,46,1);k(a,46,0);k(a,29,0);lee(v,"ctrl+c");
tx(b,"25 ");lee(v,"25 ");
k(b,29,1);ioctl(b,UI_DEV_DESTROY);close(b);sleep(2);lee(v,"se desconecta con ctrl presionado");
tx(a,"scac ");lee(v,"laptop tras desconectar: casa");
system("/bin/esteno estado; echo; /bin/esteno bloquear; echo");combo(a,125,29,56);lee(v,"-");tx(a,"scac ");lee(v,"bloqueado sigue: casa");
system("/bin/esteno desbloquear; echo");combo(a,125,29,56);lee(v,"-");tx(a,"abc");lee(oa,"salio, laptop directo");lee(v,"salio, virtual callado");
struct timespec t0,t1;combo(a,125,29,56);lee(v,"-");double mx=0,sm=0;struct input_event e;for(int i=0;i<50;i++){k(a,31,1);k(a,31,0);k(a,30,1);k(a,30,0);clock_gettime(CLOCK_MONOTONIC,&t0);k(a,57,1);while(read(v,&e,sizeof e)!=sizeof e)usleep(20);clock_gettime(CLOCK_MONOTONIC,&t1);double d=(t1.tv_sec-t0.tv_sec)*1e3+(t1.tv_nsec-t0.tv_nsec)/1e6;sm+=d;if(d>mx)mx=d;k(a,57,0);usleep(60000);while(read(v,&e,sizeof e)>0);}
printf("latencia ms promedio %.2f maxima %.2f\n",sm/50,mx);
kill(p,9);sleep(1);tx(a,"abc");lee(oa,"programa muerto a la fuerza, laptop directo");printf("FIN\n");fflush(stdout);return 0;}
