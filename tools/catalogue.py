"""Render the route research for GitHub and check the evidence against source lines."""
from pathlib import Path
import re, json, subprocess, sys, csv, tempfile, difflib
from collections import defaultdict

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / 'website'
SRC = ROOT / 'research/sources'
DEST = ROOT / 'research/catalogue'
HOST = 'https://qubered.github.io/digico-s-osc'
def lines(path):
    return (SRC/path).read_text().splitlines()
def ref(path, number, label):
    return f'[{label}](../sources/{path.replace(" ", "%20")}#L{number})'
def locate(path, needle, start=0, label=None):
    number = next(i for i,line in enumerate(lines(path),1) if i>start and needle in line)
    return ref(path,number,label or str(number))
def portable(text):
    text = re.sub(r'\]\(/files/', '](../../maps/', text)
    text = re.sub(r'\]\(/docs/', ']('+HOST+'/docs/', text)
    text = text.replace(':::caution[Read first]\n','> [!CAUTION]\n> ').replace('\n:::\n','\n')
    return '\n'.join(row.rstrip() for row in text.strip().splitlines())+'\n'
def catalogue(out):
    subprocess.run(['node','scripts/generate.mjs'],cwd=SITE,check=True)
    data=json.loads((SITE/'src/data.json').read_text())
    trace='hijack/Documentation/iPad_handshake.txt'
    model='hijack/src/model/parameter.rs'
    table='hijack/Documentation/DiGiCo S OSC Commandset_OSCpaths.csv'
    constants='repo/src/constants.js'
    packets=[(i, *l.split()[:2]) for i,l in enumerate(lines(trace),1) if l.strip()]
    if len(packets)!=444: raise ValueError('transcript changed')
    with (ROOT/'maps/S21-trace.csv').open() as stream:
        indexed=list(csv.DictReader(stream))
    if [(int(x['line']),x['sender']+':',x['path']) for x in indexed]!=packets:
        raise ValueError('transcript order or path mismatch')
    pad_start=next(i for i,l in enumerate(lines(model),1) if 'pub fn to_pad_suffix(' in l)
    groups=defaultdict(list)
    for item in data['routes']: groups[item['group']].append(item)
    intro=['# Route catalogue','','Generated from the pinned map and site guides. Every example is illustrative unless the transcript is cited. All addresses are case sensitive.','',
           '[Research index](../README.md) · [Live search]('+HOST+'/reference/) · [Source manifest](../sources/manifest.json)','',
           '## Session traffic','']
    for doc in sorted((SITE/'docs/session').glob('*.md')):
        text=portable(doc.read_text())
        intro.append(f'- [{text.splitlines()[0][2:]}]({doc.name})')
        (out/doc.name).write_text(text)
    summary=[]
    for group,items in groups.items():
        doc=group.lower().replace(' ','-')+'.md'
        intro+=['','## '+group,'','| Control | GP export | Pad encoder | First query | First report |','|---|---|---|---|---|']
        page=['# '+group,'','[All controls](README.md) · [Protocol notes](../../docs/protocol.md)','']
        for r in items:
            name=r['key']
            slug=r['path'].split('/')[-2]
            a=locate(table,r['gp']+'\t',label='GP') if r['gp'] else '—'
            b=locate(model,'ParameterPath::'+name+('(' if any(x in r['ipad'] for x in ('{eq}','{dyn}','{send}','{matrix}','{group}','{geq}')) else ' =>'),pad_start,'Pad') if r['ipad'] else '—'
            c=locate(constants,"id: '"+r['gp_id']+"'",label='Companion') if r['gp_id'] else '—'
            observed=[[],[]]
            if r['ipad']:
                exprs=[re.compile(re.sub(r'\{\w+\}',r'[0-9]+',t.replace('{family}','('+'|'.join(r['families'])+')'))) for t in (r['ipad'],r['ipad_first']) if t]
                for i,who,path in packets:
                    if any(pattern.fullmatch(path.removesuffix('/?')) for pattern in exprs):
                        observed[int(who=='S21:')].append(i)
            q,rx=[ref(trace,x[0],str(x[0])) if x else '—' for x in observed]
            summary.append((name,*map(len,observed)))
            intro.append(f"| [{r['name']}]({doc}#control-{slug}) | {a} | {b} | {q} | {rx} |")
            content=portable((SITE/'docs/routes'/(slug+'.md')).read_text())
            page += [f'<a name="control-{slug}"></a>','',content.splitlines()[0],'',
                     ' · '.join(x for x in [a,b,c] if x!='—')+f" · [Live page]({HOST}{r['path']})",'',
                     f"Exact trace matches for this family of paths: {len(observed[0])} queries and {len(observed[1])} reports. First matching lines: {q} / {rx}.",'',
                     '\n'.join(content.splitlines()[1:]).strip(),'']
        (out/doc).write_text('\n'.join(page))
    if len(summary)!=74 or sum(q for _,q,_ in summary)!=182 or sum(r for _,_,r in summary)!=198:
        raise ValueError('Exact route counts do not match the trace classification')
    intro+=['','## Reading the evidence','','The two trace columns link to the earliest exact matches in the redacted transcript. A dash means no matching path in that direction. The 10 main/alt replies and single Cgs_level query are spelling variants, listed separately in [trace variants](variants.md). An outbound query does not by itself demonstrate a reply.','']
    (out/'README.md').write_text('\n'.join(intro))
    print('Verified 74 controls and 444 trace entries, including 182 exact reads and 198 reports.')
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as temp:
        out=Path(temp)
        catalogue(out)
        if '--write' in sys.argv:
            DEST.mkdir(exist_ok=True)
            for p in out.iterdir(): (DEST/p.name).write_bytes(p.read_bytes())
        subprocess.run(['diff','-ru',str(DEST),str(out)],check=True)
