import React,{useState} from 'react'
import Link from '@docusaurus/Link'
import data from '../data.json'
const {routes,sessions}=data
const all=[...routes,...sessions]
const categories=Array.from(new Set(all.map(r=>r.group)))
export default function Directory({short=false}){
 const [q,setQ]=useState(''),[protocol,setP]=useState('All'),[group,setG]=useState('')
 let matches=all.filter(r=>{
 let isGP=r.address?r.phase.startsWith('10'):!!r.gp,isPad=r.address?!isGP:!!r.ipad
 if(group&&group!==r.group||protocol==='General OSC'&&!isGP||protocol==='iPad'&&!isPad||protocol==='Session'&&!r.address)return false
 const keys=[r.name,r.group,r.gp,r.companion,r.ipad,r.ipad_first,r.gpExample,r.padExample,r.altExample,r.key,r.gp_id,r.detail,r.desc,r.notes,...(r.families||[])].filter(Boolean).join(' ').toLowerCase()
 const term=q.trim().toLowerCase().replace(/\/\?$/,'')
 if(term.startsWith('/')){
 const paths=[r.address,r.gp,r.companion,...(r.families||[]).flatMap(f=>[r.ipad,r.ipad_first].filter(Boolean).map(a=>a.replace('{family}',f)))].filter(Boolean)
 if(r.address?.startsWith('/{family}'))return keys.includes(term)
 return keys.includes(term)||paths.some(a=>new RegExp('^'+a.toLowerCase().replace(/\/\?$/,'').replace(/\{\w+\}/g,'[^/]+')+'$').test(term))
 }
 return term.split(/\s+/).every(w=>keys.includes(w))
 })
 const limited=short&&!q&&!group&&protocol==='All'
 return <div className="directory"><div className="filters"><div className="searchbox"><svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" strokeWidth="2"><circle cx="10" cy="10" r="7"/><path d="M15 15l6 6"/></svg><input type="search" aria-label="Search routes" placeholder="Search by control or paste an OSC address" value={q} onChange={e=>setQ(e.target.value)}/></div><select aria-label="Protocol" value={protocol} onChange={e=>setP(e.target.value)}>{['All','General OSC','iPad','Session'].map(x=><option key={x} value={x}>{x==='All'?'All protocols':x}</option>)}</select><select aria-label="Section" value={group} onChange={e=>setG(e.target.value)}><option value="">All sections</option>{categories.map(x=><option key={x}>{x}</option>)}</select></div>
 <div className="rowlabel"><span aria-live="polite">{limited?'Common controls':matches.length+' matching entries'}</span>{limited?<Link to="/reference/">Browse all 120 entries</Link>:<button onClick={()=>{setQ('');setP('All');setG('')}}>Clear filters</button>}</div>
 <div className="colkeys"><span>Control</span><span>General OSC</span><span>iPad</span></div>
 {(limited?[routes[1],routes[2],routes[4],routes.find(r=>r.key==='EqBandGain'),routes.find(r=>r.key==='SendLevel'),sessions.find(x=>x.address==='/Meters/values')]:matches).map(r=><Link className="routeRow" key={r.path} to={r.path}><span>{r.address?r.group:r.name}<small>{r.address?r.direction:r.group}</small></span>{r.address?<code style={{gridColumn:'2/-1'}}>{r.address}</code>:<><code>{r.gpExample||'—'}</code><code>{r.padExample||'—'}</code></>}</Link>)}
 {!matches.length&&<p>No routes found. Try a shorter path or clear the filters.</p>}
 <p className="hint">Examples use the first eligible family and strip 2. Search matches templates, including unverified indices. Check the route page before sending.</p></div>
}
