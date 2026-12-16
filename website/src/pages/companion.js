import useBaseUrl from '@docusaurus/useBaseUrl'
import React from 'react'
import Layout from '@theme/Layout'
export default function Page(){const file=useBaseUrl('/files/DiGiCo-S.html');return <Layout title="Companion explorer"><div style={{padding:'8px 3vw'}}><a href={file} download>Download Companion explorer for offline use</a></div><iframe title="Companion explorer" style={{border:0,width:'100%',height:'calc(100dvh - 114px)'}} src={file}/></Layout>}
