from pathlib import Path as P
import json,re,csv,zipfile
O=P('../../outputs')
D=json.loads((O/'DiGiCo-S.json').read_text())
H='https://github.com/pob31/S21_HiJack/blob/ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e/'
def read(f):return P(f).read_text()
s=read('src/model/parameter.rs')
def part(a,b):return s.split('pub fn '+a+'(',1)[1].split('pub fn '+b+'(',1)[0]
def parse(a,b):
 out={}
 for k,arg,path in re.findall(r'ParameterPath::(\w+)(?:\((\w+)\))? => Some\((?:format!\(\s*)?"([^"]+)"',part(a,b)):
  out[k+('First' if arg=='1' else '')]=path
 return out
gp=parse('to_gp_osc_suffix','to_pad_suffix')
pad=parse('to_pad_suffix','to_ipad_suffix')
print(len(gp),len(pad))
assert len(gp)==56
ranges={l.split('\t')[0]:l.split('\t')[2].strip() for l in read('Documentation/DiGiCo S OSC Commandset_OSCpaths.csv').splitlines()[1:] if l.strip()}
params={p['path'].replace('/input/fader','/fader').replace('/input/name','/name'):p for p in D['parameters']}
def gpath(k):
 return '/channel/{channel}/'+gp[k].replace('{}','{band}').replace('{s}','{send}') if k in gp else ''
assert set(map(gpath,gp))=={a for a in params if a.startswith('/channel/')}
types=read('src/osc/ipad_parse.rs').split('// Boolean parameters')[1].split('// Everything else')[0]
booleans=set(re.findall('ParameterPath::(\\w+)',types.split('// Integer')[0]))
ints=set(re.findall('ParameterPath::(\\w+)',types.split('// Integer')[1]))
prefix=['Input_Channels','Aux_Outputs','Group_Outputs','Matrix_Outputs','Control_Groups','Graphic_EQ','Matrix_Inputs']
trace=read('Documentation/iPad_handshake.txt').splitlines()
rows=[]
def make(k):
 a=gpath(k);p=params.get(a,{})
 suffix=pad.get(k,'').replace('{}','{eq}' if k.startswith('Eq') else '{dyn}').replace('{b}','{geq}').replace('{s}','{matrix}' if k.startswith('Matrix') else '{send}').replace('{g}','{group}')
 scope=prefix[:4]
 if k in ['Mute','Fader','Solo','Name']:scope=prefix
 if k.startswith('Geq'):scope=['Graphic_EQ']
 if k.startswith('Matrix'):scope=['Matrix_Inputs']
 if k.startswith(('Send','GroupSend')) or k in 'Pan AnalogGain TotalGain GainTracking Balance Width Phantom MainAltIn StereoMode MasterBusOn'.split():scope=prefix[:1]
 tag='s' if k=='Name' else 'f' if k in booleans else 'i' if k in ints else 'f'
 unit=p.get('unit','')
 r={'AnalogGain':'−20 … +60 dB','Polarity':'0 / 1 / 2 / 3','EqBandCurve':'0 / 1','EqBandDynOverUnder':'0 / 1','Dyn1MultibandDeesser':'0 / 1','GeqBandGain':'−12 … +12 dB','MatrixSendLevel':'dB','Pan':'0 … 1, centre 0.5','SendPan':'0 … 1, centre 0.5','Fader':'dB, −150 captured','SendLevel':'dB','CgLevel':'membership mask','CgMute':'membership mask','Name':'string'}.get(k,'0 / 1' if k in booleans else (ranges.get(a,'')+' '+unit).strip() or 'unspecified')
 note={'Name':'Companion inserts /input before name.','Fader':'Companion inserts /input before fader. Field note 14 records /channel/106/fader.','MainAltIn':'Trace replies with Channel_Input/main/alt_in. Parser expects main_alt_in.','MasterBusOn':'Group_Send/17 is master assignment in code. Master strip 120 has no Pad mapping. Verify on expanded desks.','GroupSendOn':'17 is reserved by the parser. Check session numbering.','Polarity':'Companion exposes only 0 and 1.','Dyn1Gain':'Band 1 uses comp_gain. Other bands use comp_auto-gain_N.','Dyn1Listen':'All bands use a suffix, including _1.','Dyn2KeySolo':'Separate from GP Dyn2Listen.','CgLevel':'Bit positions are not established here.','CgMute':'Bit positions are not established here.'}.get(k,'')
 if k.startswith('Send'):note='HiJack uses a bus slot. Companion uses a destination OSC number. Verify before writing.'
 if k.startswith('EqBand'):note+=' EQ low → high uses 4, 3, 2, 1.'
 if k+'First' in pad:note+=' Low/single has no suffix. Mid uses 3 and high uses 2.'
 first=pad.get(k+'First','')
 path='/{family}/{n}/'+suffix if suffix else ''
 def captured(direction):
  return sorted(set(l.split('/')[1] for l in trace if suffix and l.startswith(direction+': /') and l.split()[1].removesuffix('/?').endswith('/'+suffix) and l.split('/')[1] in scope))
 rows.append(dict(key=k,name=p.get('name',re.sub('([a-z])([A-Z])',r'\1 \2',k)),families=scope,companion=p.get('path',''),gp=a,gp_table_range=ranges.get(a,''),gp_id=p.get('id',''),ipad=path,ipad_first='/{family}/{n}/'+first if first else '',ipad_query=path+'/?' if path else '',ipad_tag=tag if path else '',ipad_range_hint=r if path else '',ipad_feedback=path,trace_queries=captured('iPad'),trace_reports=captured('S21'),notes=note.strip()))
for k in dict.fromkeys([*gp,*[k for k in pad if not k.endswith('First')]]):make(k)
print(len(rows),sum(bool(r['ipad']) for r in rows),set(pad)-set(gp))
hand=read('src/console/ipad_handshake.rs').split('const BASE_QUERIES:')[1].split('];')[0]
queries=re.findall('"(.*?)"',hand)
assert len(queries)==9
flows=[]
def flow(phase,direction,path,args,detail):flows.append(dict(phase=phase,direction=direction,path=path,args=args,detail=detail))
for i,q in enumerate(queries):
 flow('01 Config','TX',q,'none','Request '+str(i+1)+' of 9, back-to-back')
for a,t in [('Snapshots/Current_Snapshot','integer index'),('Console/Name','string, model and serial split at first space'),('Console/Session/Filename','optional string'),('Console/Multis','integer'),('Console/Aux_Outputs/types','per slot, 1 aux or 0 group')]+[('Console/'+x+'/modes','per slot, 1 mono or 2 stereo') for x in prefix[:3]]+[('Console/'+x,'count') for x in prefix+['Talkback_Outputs']]:
 flow('02 Replies','RX','/'+a,t,'Collect for 5 s. Counts may arrive together after /Console/Channels/?.')
flow('03 Layout','TX','/Layout/Layout/Banks/?','none','After configuration window')
flow('04 Banks','RX','/Layout/Layout/Banks','side, bank number, label, two unknown fields, repeated family and index or 0 for empty','Collect for another 5 s. Accept late config. Ten bank records. Preserve variable-length tails. Right bank 5 has nine trailing zeros in the transcript.')
flow('05 Clear','TX','/Meters/clear','none','Best effort. A completed timer alone does not confirm connectivity.')
flow('06 Feedback','TX','/{family}/{n}/{suffix}/?','none','Generic Pad query. Captured app polls faders then visible strip controls. Direct handshake ends after clear.')
flow('06 Feedback','RX','/{family}/{n}/{suffix}','first typed value','Same address without /?. Snapshot changes and runtime config are separate events.')
flow('07 Metering','TX','/Input_Channels/{n}/Channel_Input/post_meter','slot, 1','Capture only. Argument tags and second field meaning unknown. Not emitted by direct handshake.')
flow('07 Metering','RX','/Meters/values','repeated slot, raw value','May arrive before clear. Parser accepts numeric pairs. No proven calibration or slot lifetime.')
flow('08 Trace extras','TX','/Snapshots/Surface_Snapshot/?','none','Captured app only. Omitted from direct handshake.')
flow('08 Trace extras','RX','/Snapshots/Surface_Snapshot','0 observed','Not decoded by the snapshot handler.')
flow('08 Trace extras','RX','/Input_Channels/{n}/Channel_Input/main/alt_in','0 observed','Captured spelling differs from parser and query.')
flow('08 Trace extras','TX','/Input_Channels/5/Cgs_level/?','none','Single case variant in transcript. Prefer CGs_level.')
flow('09 Diagram only','TX?','/Input_Channels/{n}/EQ/flatten','unknown','Diagram only. No encoder or confirmation. Do not assume a query is safe.')
flow('09 Diagram only','TX?','/Group_Outputs/{n}/Group_Send/{group}/group','unknown','Diagram only. No matching S21_HiJack parameter.')
for p in D['parameters']:
 if p['scope']=='global':
  a=p['path'].replace('snapshots/next','snapshots/fire/next').replace('snapshots/previous','snapshots/fire/previous')
  flow('10 GP system',{'counts':'TX/RX','snapshot_fire':'TX/RX','console_ping':'TX/RX','pong':'TX/RX'}.get(p['id'],'TX'),a,{'counts':'empty query → inputs, aux, groups, CG, matrices, master','snapshot_fire':'integer'}.get(p['id'],'none'),'Companion '+p['path'] if a!=p['path'] else 'HiJack GP codec')
flow('10 GP system','RX','/console/channel/counts/{type}','integer','Legacy parser compatibility')
meter=[dict(line=i,input=int(l.split('/')[2]),slot=int(l.split()[2]),flag=int(l.split()[3])) for i,l in enumerate(trace,1) if '/post_meter ' in l]
raw=next(l for l in trace if '/Meters/values ' in l)
assert len(meter)==10
D.update(hijack=H,licenseHiJack=read('LICENSE-MIT'),crosswalk=rows,session=flows,meterRegistrations=meter,meterSample=list(map(int,raw.split()[2:])),families=prefix,indices=dict(eq=[4,3,2,1],dyn=[1,3,2],cgBase=0,geq=[1,32],gpBandBase=0),rangePolicy='Pad hints use iPad_commands.png and matching GP table units where available. Neither is a verified clamp. Companion ranges remain under parameters.',traceSource=H+'Documentation/iPad_handshake.txt')
for file,L in [('Crosswalk',rows),('Session',flows)]:
 with (O/(file+'.csv')).open('w',newline='') as f:
  w=csv.DictWriter(f,fieldnames=L[0]);w.writeheader()
  for row in L:w.writerow({k:' | '.join(v) if isinstance(v,list) else v for k,v in row.items()})
(O/'S-Series-v2.json').write_text(json.dumps(D,indent=2,ensure_ascii=False))
# Compare every transcript line to model or explicitly identified capture-only messages.
known={x['path'] for x in flows if x['phase'][:2] not in ['06','09','10']}
from collections import Counter
tot=Counter()
for l in trace:
 if not l.strip(): continue
 path=l.split()[1]
 if path in known:tot['session or special case']+=1;continue
 m=re.fullmatch('/([^/]+)/(\\d+)/(.+)',path.removesuffix('/?'))
 assert m,path
 fam,n,suf=m.groups()
 if suf=='Channel_Input/post_meter':tot['post_meter']+=1;continue
 if suf=='Channel_Input/main/alt_in':tot['main/alt_in variant']+=1;continue
 assert any(fam in r['families'] and r['ipad']=='/{family}/{n}/'+suf for r in rows),path
 tot['parameter queries' if path.endswith('/?') else 'parameter reports']+=1
print(tot,sum(tot.values()))
D['traceCheck']=tot
D['routing']={'GP':'Use /channel/{channel}. HiJack uses bus slot in send paths, Companion uses destination channel. Compare on a test desk.','Pad':'Family indices from the desk. Control Groups start at 0. Group_Send 17 is reserved by the source for master assignment. Never derive bus paths solely from total counts.','query':'Append /? to the selected Pad path, including the low-band override. Expect unsuffixed feedback. GP queries have no suffix.','echo':'Compare address and value with writes in the last 500 ms. Do not re-send echoes.','pan':'Pad = (signed + 1) / 2. Signed = 2 × Pad − 1.','meter':'Repeated slot and raw value. Retain registration context separately. No dB conversion established.'}
(O/'S-Series-v2.json').write_text(json.dumps(D,indent=2,ensure_ascii=False))
old=(O/'DiGiCo-S.html').read_text()
style=old.split('<style>')[1].split('</style>')[0]
html=read('../v2.html').replace('STYLE',style).replace('LEGACY',json.dumps(old).replace('</','<\\/')).replace('D=DATA,','D='+json.dumps(D)+',')
(O/'S-Series-v2.html').write_text(html)
with (O/'S21-trace.csv').open('w',newline='') as f:
 w=csv.writer(f);w.writerow(['line','sender','path','arguments_as_transcribed','classification'])
 for i,l in enumerate(trace,1):
  if not l.strip():continue
  who,a,*args=l.split()
  if a=='/Console/Name' and args:args=['S21','[serial omitted]']
  label='session'
  if '/Meters/' in a or 'post_meter' in a:label='meter'
  elif 'main/alt_in' in a or 'Cgs_level' in a:label='spelling variant'
  elif a.startswith(('/Snapshots/','/Layout/','/Console/')):label='session'
  else:label='query' if a.endswith('/?') else 'feedback'
  w.writerow([i,who.rstrip(':'),a,' '.join(args),label])
