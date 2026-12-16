import fs from 'node:fs'
import assert from 'node:assert/strict'
import notes from './notes.mjs'
const D=JSON.parse(fs.readFileSync('../maps/S-Series-v2.json'))
const write=fs.writeFileSync
for(const dir of ['docs/routes','docs/session','static/files']){fs.rmSync(dir,{recursive:true,force:true});fs.mkdirSync(dir,{recursive:true})}
for(let file of fs.readdirSync('../maps'))fs.copyFileSync('../maps/'+file,'static/files/'+file)
for(let file of fs.readdirSync('../licenses'))fs.copyFileSync('../licenses/'+file,'static/files/'+file)
const guides=['start','wire','addressing','feedback','meters','multi-client','examples','testing','downloads']
const groups={},routes=[],sessions=[]
const label={InsertAEnabled:'Insert A enable',InsertBEnabled:'Insert B enable',CgLevel:'CG level membership',CgMute:'CG mute membership',GeqBandGain:'Graphic EQ band gain',GeqEnabled:'Graphic EQ enable',Dyn1MultibandDeesser:'Dyn 1 multiband / de-esser',Dyn2KeySolo:'Dyn 2 key solo',EqBandCurve:'EQ band curve',EqBandDynOverUnder:'Dynamic EQ over / under',MasterBusOn:'Master assignment',GroupSendOn:'Group assignment',MainAltIn:'Main / alternate input',AnalogGain:'Analogue gain',Phantom:'Phantom power',Dyn1CrossoverHigh:'Dyn 1 HP crossover',Dyn1CrossoverLow:'Dyn 1 LP crossover'}
const code=x=>'`'+x+'`',block=x=>'\n```text\n'+x+'\n```\n'
const tags={f:'32-bit float',i:'32-bit integer',s:'OSC string',T:'true, no payload'}
const examples={Name:'"Vox 2"',Fader:-12,Pan:0,Trim:3,DelayTime:0.025,AnalogGain:20,DigitubeDrive:2,DigitubeBias:1,EqBandGain:-3,GeqBandGain:-2,Dyn2Range:-30,SendLevel:-18,MatrixSendLevel:-12,HighpassFrequency:100,LowpassFrequency:12000,Dyn1CrossoverHigh:3000,Dyn1CrossoverLow:200,Dyn2Highpass:80,Dyn2Lowpass:8000}
for(let r of D.crosswalk){
 const k=r.key,p=D.parameters.find(p=>p.id===r.gp_id),name=label[k]||r.name
 assert(notes[k],k)
 const group=/^Geq/.test(k)?'Graphic EQ':/^Dyn1/.test(k)?'Dynamics 1':/^Dyn2/.test(k)?'Dynamics 2':/^(Eq|Highpass|Lowpass)/.test(k)?'EQ and filters':/^(Send|Group|Matrix|Master|Cg)/.test(k)?'Sends and routing':/^(Name|Fader|Mute|Solo|Pan|TotalGain)$/.test(k)?'Channel strip':'Input and inserts'
 const slug=k.replace(/([a-z0-9])([A-Z])/g,'$1-$2').toLowerCase()
 ;(groups[group]??=[]).push('routes/'+slug)
 const f=r.families[0],dyn=r.ipad.includes('{dyn}'),eq=r.ipad.includes('{eq}'),hasSend=k.startsWith('Send')
 const resolve=(a,b=0,s=3)=>a.replace('{channel}','2').replace('{family}',f).replace('{n}','2').replace('{band}',b).replace('{eq}',4-b).replace('{dyn}',[1,3,2][b]).replace('{send}',s).replace('{matrix}','5').replace('{group}','4').replace('{geq}','12')
 const gp=resolve(r.gp),pad=resolve(r.ipad_first||r.ipad),alt=resolve(r.companion,0,72)
 const val=examples[k]??(/Threshold/.test(k)?-24:/Frequency/.test(k)?1000:/Ratio/.test(k)?4:/Attack/.test(k)?0.005:/Release|Hold/.test(k)?0.05:/Gain/.test(k)?3:/Pan|Balance|Width|Mode|Cg|Curve|AltIn|Phantom/.test(k)?0:1)
 const gpTag=p?.kind==='bool'?'T':p?.tag.slice(1)
 const example=(a,t,x)=>a+'  ,'+t+(t==='T'?'':'  '+(t==='f'&&Number.isInteger(x)?x+'.0':x))
 const logical=k==='TotalGain'||/Phantom|MainAltIn|StereoMode|Cg|AnalogGain|MasterBusOn|GroupSendOn|Insert|Solo|Listen/.test(k)
 const desc=notes[k]
 const path='/docs/routes/'+slug+'/'
 routes.push({...r,name,path,group,desc,gpExample:gp,padExample:pad,altExample:alt})
 let md='# '+name+'\n\n'+desc+'\n\n**Scope in the model** · '+r.families.map(code).join(', ')+'.\n\n'
 if(logical)md+=':::caution[Read first]\n'+(k==='TotalGain'?'Read-only feedback. Do not send a value.':'Examples below show reads and illustrative reports only. Confirm the physical routing and control state before changing this parameter.')+'\n:::\n\n'
 md+='## Address and payload\n\n| Interface | Template | Type | Range or encoding |\n|---|---|---|---|\n'
 if(gp)md+='| GP · HiJack | '+code(r.gp)+' | '+code(','+gpTag)+(gpTag==='T'?' or '+code(',F'): ' '+tags[gpTag])+' | '+(r.gp_table_range||'text')+' '+(p.unit||'')+' |\n| GP · Companion | '+code(r.companion)+' | '+code(p.tag)+' | '+(p.min!=null?p.min+' … '+p.max+' '+(p.unit||'')+' · step '+p.step:p.kind)+' |\n'
 if(pad)md+='| iPad | '+code(r.ipad)+' | '+code(','+r.ipad_tag)+' '+tags[r.ipad_tag]+' | '+r.ipad_range_hint+' |\n'
 if(r.ipad_first)md+='| iPad · low / single | '+code(r.ipad_first)+' | '+code(','+r.ipad_tag)+' | same as above |\n'
 md+='\n'+(gp&&pad?'Both codecs expose this control.':gp?'The pinned Pad encoder has no corresponding path.':'The pinned GP encoder has no corresponding path.')+' Ranges are source hints. Companion steps describe its interface. [Resolve channel and band numbers](/docs/addressing/).\n\n'
 if(r.notes||p?.note)md+='**Source notes.** '+r.notes+' '+(p?.note||'')+'\n\n'
 if(gp&&alt!==gp)md+='**Address difference.** The Companion example is '+code(alt)+'. '+(hasSend?'This assumes slot 3 corresponds to GP strip 72. Confirm with a manual send movement.':'Test the read on the intended firmware before choosing a spelling.')+'\n\n'
 if(eq||dyn||r.gp.includes('{band}')){
 let labels=k.startsWith('Eq')?['Low','Low mid','High mid','High']:['Low / single','Mid','High']
 md+='## Band lookup for input 2\n\n| Band | GP | iPad |\n|---|---|---|\n'+labels.map((l,i)=>'| '+l+' | '+(gp?code(resolve(r.gp,i)):'—')+' | '+(pad?code(resolve(i===0&&r.ipad_first||r.ipad,i)):'—')+' |').join('\n')+'\n\n'
 }
 md+='## Worked messages\n\n'+(f==='Input_Channels'?'Input 2':f==='Graphic_EQ'?'Graphic EQ 2':'Matrix input 2')+(eq?' · low EQ band':dyn?' · low or single band':hasSend?' · destination slot 3':'')+'. Read the lines as decoded OSC. TX goes to the desk and RX comes back. The reports are illustrative. [How to encode packets](/docs/wire/).\n'
 for(const [a,t,x,title] of [[gp,gpTag,val,'General OSC'],[pad,r.ipad_tag,/^(Pan|SendPan)$/.test(k)?0.5:val,'iPad']]){
 if(!a)continue
 const pa=title==='iPad',report=k==='MainAltIn'?a.replace('main_alt_in','main/alt_in'):a
 md+='\n### '+title+'\n'+block('TX  '+a+(pa?'/?':'')+'  ,\nRX  '+example(report,t,x)+(!logical?'\n\nSet example\nTX  '+example(a,t,x):''))+'\n'
 }
 if(p?.kind==='bool')md+='GP uses a type-only true or false tag here. '+(pad?'Pad writes use floats 1.0 and 0.0. ':'')+'Companion can also use integer or text booleans.\n\n'
 md+='## Evidence\n\n'+(r.trace_reports.length?'The transcript includes this suffix for '+r.trace_reports.map(code).join(', ')+'.':'No exact report for this template was identified in the short transcript. Support here comes from the source mapping.')+' Look up '+code(k)+' in the [crosswalk](/files/Crosswalk.csv) or inspect the [parameter model]('+D.hijack+'src/model/parameter.rs) and [Pad decoder]('+D.hijack+'src/osc/ipad_parse.rs). [Verification limits](/docs/testing/).\n'
 write('docs/routes/'+slug+'.md',md)
}
const specs=[
 ['handshake','Connection handshake',[1,2,3,4,5],'Bind the receive socket first. Send the nine configuration queries in table order, then collect replies for five seconds. Ask for layout banks and allow another five seconds for banks and late configuration. Finish with a best-effort meter clear. HiJack chooses those waits. A timeout alone does not prove connectivity.'],
 ['stream','Feedback and meter messages',[6,7],'The recorded iPad requests faders and visible strip state after startup. HiJack’s direct handshake stops at the clear. Use a separate consumer for high-rate meter frames.'],
 ['variants','Trace and diagram variants',[8,9],'These observations do not form another phase of the direct handshake. Retain the original spelling when logging. The diagram-only entries have no matching encoder. Never send them to discover what they do.'],
 ['system','GP system and snapshots',[10],'Keep system traffic separate from parameter reads. Snapshot fire takes an integer and can change the entire mix. Next and previous execute without values. Do not issue them as connection probes.']]
for(let [slug,title,ids,intro] of specs){
 let md='# '+title+'\n\n'+intro+'\n\nTX means client to desk. RX means desk to client. Each block uses decoded notation. The comma alone means an empty OSC argument list.\n\n'
 if(slug==='handshake')md+='## Connection order\n'+block(D.session.slice(0,9).map(x=>x.path+'  ,').join('\n')+'\n[collect configuration for 5 seconds]\n/Layout/Layout/Banks/?  ,\n[collect banks for 5 seconds]\n/Meters/clear  ,')+'\nThe captured app also repeats some requests and asks for [Surface Snapshot](/docs/session/variants/). A layout record starts with side, bank, label and two unknown fields. Decode a zero as an empty strip and a family plus number as an occupied strip. Some families such as Solo_Outputs are ignored by the model.\n\n'
 if(slug==='system')md+='## Snapshot precautions\n\nThe Companion UI accepts recall numbers 0–1000. That limit does not guarantee that a snapshot exists. Observe the current snapshot on Pad and confirm desk numbering first. The following example is descriptive only. Use a test session with outputs secured. No create, update or delete command is established here.\n\n'
 for(const [i,x] of D.session.entries()){
 if(!ids.includes(parseInt(x.phase)))continue
 const anchor='message-'+i
 sessions.push({...x,name:x.path,path:'/docs/session/'+slug+'/#'+anchor,address:x.path,group:title})
 const line=fs.readFileSync('../maps/S21-trace.csv','utf8').split(/\r?\n/).find(l=>l.includes(','+x.path+',')&&l.includes(x.direction==='TX'?',iPad,':',S21,'))
 md+='<a id="'+anchor+'"></a>\n\n## '+x.direction+' '+code(x.path)+'\n\n**Arguments** · '+x.args+'. '+x.detail+'\n\n'
 if(line)md+='Recorded at [transcript line '+line.split(',')[0]+'](/files/S21-trace.csv). '+(x.direction==='RX'?'The text preserves values without OSC tags.':'')+'\n'+block(line.split(',').slice(2,-1).join(' ').replaceAll('"','').trim()+(x.direction==='TX'&&x.args==='none'?'  ,':''))+'\n'
 else if(slug==='system')md+=block(x.path+(x.path.endsWith('/fire')?'  ,i  7':x.path.endsWith('/counts')?'  ,\nIllustrative RX  /console/channel/counts  ,iiiiii  48 8 8 10 8 1':x.path.endsWith('{type}')?'  ,i  48':'  ,'))+'\n'
 else if(slug==='stream')md+=block(x.path.includes('meter')?'/Input_Channels/1/Channel_Input/post_meter  0 1':'/Input_Channels/2/fader'+(x.direction==='TX'?'/?  ,':'  ,f  -12.0'))+'\n'
 }
 md+='\n## Related material\n\n[Feedback state](/docs/feedback/) · [Meter analysis](/docs/meters/) · [Source checks](/docs/testing/) · [Session CSV](/files/Session.csv)\n'
 write('docs/session/'+slug+'.md',md)
}
assert.equal(routes.length,74);assert.equal(sessions.length,46)
write('src/data.json',JSON.stringify({routes,sessions}))
const cat=(label,items,collapsed=true)=>({type:'category',label,items,collapsed})
write('sidebars.json',JSON.stringify({reference:[cat('Using the protocols',guides,false),cat('Session messages',specs.map(x=>'session/'+x[0]),false),...Object.entries(groups).map(([k,v])=>cat(k,v))]}))

