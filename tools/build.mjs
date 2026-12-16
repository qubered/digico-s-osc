import * as c from './repo/src/constants.js'
import {displayRange,encodeParamArgs} from './repo/src/values.js'
import {ConsoleState} from './repo/src/state.js'
import {encodeMessage,decodePacket} from './repo/src/osc-codec.js'
import {readFileSync as read,writeFileSync as write} from 'node:fs'
import assert from 'node:assert/strict'
const source='https://github.com/WillieDaWonka/companion-module-digico-s/tree/88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d',license=read('LICENSE','utf8'),state=new ConsoleState()
const notes={fader:'Module clamps at −90 dB and displays −inf. Source reports a desk floor of −150 dB. Check normalisation.',send_level:'Code allows +10 dB. HELP and the reported export stop at 0 dB. Module displays −90 as −inf.',eq_band_gain:'±18 dB is a correction of the reported 18…18 export.',digitube_bias:'Code uses 0–100. HELP says 0–10. Actual limits unknown.',total_gain:'Feedback and query only. No gain write.',console_resend:'Requests a burst of property reports. Table says rw. No dedicated reply payload is defined.',console_ping:'Keepalive every 3 seconds. Watch for /console/pong.',snapshot_fire:'Integer recalls a snapshot. The module also offers a no-argument query. Verify offline before use.',send_enabled:'Send on/off or group assignment, depending on destination.'}
const parameters=c.PARAMETERS.map(p=>({...p,displayRange:displayRange(p),query:p.kind!=='trigger',tag:({int:',i',float:',f',string:',s',bool:',T / ,F',trigger:','})[p.kind],note:notes[p.id]??(/_(mode|knee)$/.test(p.id)?'0–10 is a module assumption. No enum names supplied.':p.enumLabels?'0 normal · 1 inverted':'')}))
for(const [id,name,path,note] of [['pong','Ping response',c.ADDRESS.PONG,'Transport consumes this reply without reading its arguments.'],['counts','Channel counts',c.ADDRESS.CHANNEL_COUNTS,'Logs all values. Types, order and count are unspecified. Does not select layout.']])parameters.push({id,name,path,note,category:'Console',scope:'global',kind:'unspecified',access:'r',query:false,tag:'unknown'})
const layouts={},out='../../outputs/',save=(file,data)=>write(out+file,data)
const csv=rows=>rows.map(r=>r.map(v=>'"'+String(v??'').replaceAll('"','""')+'"').join(',')).join('\r\n')+'\r\n'
const cols=['id','category','name','path','scope','kind','access','tag','min','max','step','unit','query','note']
save('Templates.csv',csv([cols,...parameters.map(p=>cols.map(k=>p[k]))]))
for(const mode of Object.values(c.CHANNEL_MODE)){
const m=c.getChannelModel(mode),channels=c.buildChannelDescriptors(m),sends=c.buildSendChoices(m),rows=[],seen=new Set()
for(const p of parameters)for(const ch of p.scope==='global'?[{}]:channels)for(const b of p.scope==='eqband'?c.buildEqBandChoices():p.scope==='dynband'?c.buildDynBandChoices():p.scope==='send'?sends:[{}]){
const vars={channel:ch.osc,[p.scope==='send'?'send':'band']:b.id},a=c.resolvePath(p.path,vars)
assert(!seen.has(a)&&!a.includes('{'));seen.add(a)
if(p.kind!=='unspecified'){
assert.equal(state.lookup(a).param.id,p.id)
const args=encodeParamArgs(p,p.min??(p.kind==='string'?'Vox':true),{})
assert.equal(decodePacket(encodeMessage(a,args))[0].address,a)
}
rows.push([a,p.id,ch.label,b.label,p.access,p.tag,p.min,p.max,p.unit,p.query,p.note])
}
layouts[mode]={channels,sends,count:rows.length}
console.log(mode,rows.length)
save(mode+'.csv',csv([['address','id','channel','band_or_destination','access','native_tag','min','max','unit','query','note'],...rows]))
}
const data={source,license,layouts,parameters,defaultBandBase:0,eq:c.buildEqBandChoices(),dyn:c.buildDynBandChoices(),defaults:{consolePort:8000,localPort:9000,normalise:false,boolFormat:'auto',pollSeconds:60}}
save('DiGiCo-S.json',JSON.stringify(data,null,2))
save('DiGiCo-S.html',read('../map.html','utf8').replace('DATA_HERE',()=>JSON.stringify(data)))
