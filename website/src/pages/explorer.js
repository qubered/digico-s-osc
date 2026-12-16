import useBaseUrl from '@docusaurus/useBaseUrl'
import React from 'react'
import Layout from '@theme/Layout'
export default function Page(){const file=useBaseUrl('/files/S-Series-v2.html');return <Layout title="Combined OSC explorer"><div style={{padding:'8px 3vw'}}><a href={file} download>Download Combined OSC explorer for offline use</a></div><iframe title="Combined OSC explorer" style={{border:0,width:'100%',height:'calc(100dvh - 114px)'}} src={file}/></Layout>}
