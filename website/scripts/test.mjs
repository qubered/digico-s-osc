import fs from 'node:fs'
import {execFileSync} from 'node:child_process'
import assert from 'node:assert/strict'
const d=JSON.parse(fs.readFileSync('src/data.json'))
const source=JSON.parse(fs.readFileSync('../maps/S-Series-v2.json'))
assert.equal(d.routes.length,74)
assert.equal(d.sessions.length,46)
assert.equal(new Set(d.routes.map(r=>r.path)).size,74)
for(const r of [...d.routes,...d.sessions]){
 const [url,anchor]=r.path.split('#')
 const page=fs.readFileSync('build'+url+'index.html','utf8')
 assert(!page.includes('undefined  ,'),r.path)
 if(anchor)assert(page.includes('id="'+anchor+'"'),r.path)
 else{
 const md=fs.readFileSync('docs/'+url.slice(6,-1)+'.md','utf8')
 for(const a of [r.padExample,r.gpExample].filter(Boolean)){
 assert(!/[{}]/.test(a),a)
 assert(md.includes('TX  '+a+(a===r.padExample?'/?':'')+'  ,'),a)
 }
 if(r.key==='TotalGain'||r.key==='Phantom')assert(!md.includes('Set example'))
 }
}
for(const file of fs.readdirSync('../maps'))assert(fs.readFileSync('../maps/'+file).equals(fs.readFileSync('build/files/'+file)))
for(const guide of ['examples','meters','addressing']){
 const text=fs.readFileSync('docs/'+guide+'.md','utf8')
 for(const [,lang,body] of text.matchAll(/```(python|js)\n([\s\S]*?)```/g))execFileSync(lang==='js'?'node':'python3',[lang==='js'?'-e':'-c',body],{cwd:'../maps'})
}
assert.deepEqual(source.indices.eq,[4,3,2,1])
execFileSync('python3',['scripts/loopback.py'],{stdio:'inherit'})
console.log('74 controls, 46 session anchors, all exports and executable guide snippets passed.')

for (const file of fs.readdirSync('build',{recursive:true}).filter(f=>f.endsWith('index.html'))) {
  const html=fs.readFileSync('build/'+file,'utf8')
  for (const [,link] of html.matchAll(/(?:href|src)="(\/[^"]*)"/g)) {
    assert(link.startsWith('/digico-s-osc/'),file+' points outside the project: '+link)
    const path=decodeURIComponent(link.split(/[?#]/)[0]).slice('/digico-s-osc/'.length)
    assert(fs.existsSync('build/'+path+(path.endsWith('/')?'index.html':'')),file+' missing '+link)
  }
}
console.log('GitHub Pages paths verified.')
