# python sonido.py: the drops sound like water, lower the bigger they are; mouse, whooshes and the final splash are placed by hand. Writes salida/banda.json.
import json,os,glob
L='~/.claude/documentos/Sonidos/sfx/'; B=L+'better-sfx/sounds/'; A=L+'sfx-library/sounds/'
b=json.load(open('salida/banda.json',encoding='utf8')); ev=json.load(open('salida/eventos.json',encoding='utf8')); e=[]
def put(f,t,nivel,tono=0,x=.5,**k): e.append({'archivo':f,'golpe':round(t,3),'nivel':nivel,'tono':round(tono,2),'pan':round((x-.5)*.9,2),'fijo':True,**k})
n=0; last=-1
for v in ev:
    if v.get('objeto')=='gota':
        s=v.get('tam',.4)
        if v['t']-last<.07: continue
        put(B+('droplet.wav','water-drop.wav','bubble.wav')[n%3],v['t'],-9+8*min(1,s),7-13*min(1.1,s)+(n%4)*.35,v['x'],dura=.6); n+=1; last=v['t']
    elif v.get('objeto')=='raton': put(B+'mouse-click.wav',v['t'],-5 if v['tam']>.3 else -9,0,v['x'],dura=.3)
    elif v['gesto']=='firma': put(A+'ambience/haz_Underwater_Splash_1.mp3',v['t'],-1,-3,.4,dura=1.6,sale=.8); put(B+'water-drop.wav',v['t'],1,-7,.4,dura=.9); put(B+'droplet.wav',v['t']+.42,-4,4,.55,dura=.5)
for f,t,q,x in (('lumoir_whoosh_chime_short_05',6.83,-3,.6),('cc0_whoosh-soft',12.6,-4,.6),('haz_whoosh_18',17.82,-4,.5),('cc0_whoosh-soft',22.75,-6,.5)): put('~/'+os.path.relpath(glob.glob(os.path.expanduser(A)+'*/'+f+'.*')[0],os.path.expanduser('~')).replace('\\','/'),t,q,0,x,dura=1.1,sale=.3)
b['musica'][0].update(en=0,hasta=24); b.update(sala='sala',relleno=False); b['efectos']=sorted(e,key=lambda q:q['golpe']); b['silencios']=[{'de':19.83,'a':20.14,'db':-18,'baja':.15,'sube':.03}]
json.dump(b,open('salida/banda.json','w',encoding='utf8'),ensure_ascii=False,indent=1); print(len(e),'gotas y clics;',n,'gotas')
