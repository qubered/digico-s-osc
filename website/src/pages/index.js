import React from 'react'
import Layout from '@theme/Layout'
import Link from '@docusaurus/Link'
import Directory from '../components/Directory'
import Packet from '../components/Packet'
export default function Home(){return <Layout title="DiGiCo S21 & S31" description="General OSC and iPad protocol reference for DiGiCo S-Series consoles"><main className="sitewrap">
<div className="mast"><div><div className="kicker">DiGiCo &nbsp; / &nbsp; S21 + S31</div><h1>S-Series OSC<br/>reference</h1><p>Look up a control, compare the two protocols and inspect the bytes exchanged with the desk.</p><div className="actions"><Link to="/docs/start/">Get connected</Link><Link to="/docs/examples/">Code examples</Link></div></div><Packet/></div>
<div className="jump">{[['addressing','Channel map','Strips, bands and buses'],['session/handshake','iPad handshake','Startup and layout'],['feedback','Feedback','Queries and echoes'],['meters','Metering','Registration and raw pairs']].map(([a,b,c])=><Link key={a} to={'/docs/'+a+'/'}>{b}<small>{c}</small></Link>)}</div>
<h2>Find a route</h2><Directory short/><div className="bottom">Independent protocol research · <Link to="/docs/testing/">Sources and hardware limits</Link></div></main></Layout>}
