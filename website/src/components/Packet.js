import React,{useState} from 'react'
export function packet(pad,ch,level,read){
 const a=pad?'/Input_Channels/'+ch+'/fader'+(read?'/?':''):'/channel/'+ch+'/fader'
 const bytes=[]
 for(const text of [a,read?',':',f']){bytes.push(...Array.from(text,x=>x.charCodeAt(0)),0);while(bytes.length%4)bytes.push(0)}
 if(!read){const b=new DataView(new ArrayBuffer(4));b.setFloat32(0,level,false);bytes.push(...new Uint8Array(b.buffer))}
 return {a,bytes}
}
export default function Packet(){
 const [pad,P]=useState(true),[ch,C]=useState(2),[db,B]=useState(-12),[read,R]=useState(false)
 const {a,bytes}=packet(pad,ch,db,read)
 return <div className="packet"><div className="phead"><b>Fader packet</b><span>OFFLINE</span></div>
 <div className="pbody"><div className="fslot"><label htmlFor="level">dB</label><input id="level" aria-label="Fader level" disabled={read} type="range" min="-60" max="10" step="1" value={db} onChange={e=>B(+e.target.value)}/><strong>{read?'—':db}</strong></div>
 <div className="pdata"><div className="pbuttons">{['General OSC','iPad'].map((l,i)=><button key={i} aria-pressed={pad===!!i} onClick={()=>P(!!i)}>{l}</button>)}</div><div className="pselect"><select aria-label="Input channel" value={ch} onChange={e=>C(+e.target.value)}>{Array.from({length:60},(_,i)=><option key={i} value={i+1}>Input {i+1}</option>)}</select><select aria-label="Message type" value={+read} onChange={e=>R(!!+e.target.value)}><option value="0">Report</option><option value="1">Query</option></select></div>
 <code>{a} <em>{read?',':',f '+db.toFixed(1)}</em></code><small>UDP payload · {bytes.length} bytes</small><div className="hex">{bytes.map(b=>b.toString(16).padStart(2,'0')).join(' ')}</div></div></div></div>
}
