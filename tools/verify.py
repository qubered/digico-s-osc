from pathlib import Path as P
import json, subprocess, csv, tempfile, os, sys, shutil
O = P(sys.argv[1]) if len(sys.argv)>1 else P(__file__).resolve().parents[1]/'maps'
if not __debug__:
    raise RuntimeError('Enable Python assertions')
d=json.loads((O/'S-Series-v2.json').read_text())
for key,f in [('crosswalk','Crosswalk'),('session','Session')]:
 with (O/(f+'.csv')).open() as file:
  rows=list(csv.DictReader(file));assert len(rows)==len(d[key]);print(f,len(rows))
for p in d['crosswalk']:
 if p['ipad']:assert p['ipad_tag'] in ['s','i','f']
assert len(set(p['key'] for p in d['crosswalk']))==74
assert len(set(p['ipad'] for p in d['crosswalk'] if p['ipad']))==62

assert sum(bool(r['gp'] and r['ipad']) for r in d['crosswalk']) == 44
assert sum(d['traceCheck'].values()) == 444
assert len(d['meterRegistrations']) == 10
for name, count in [('Templates',63), ('S21-trace',444), ('expanded_60_24',22667), ('standard_48_16',16275)]:
    with (O/(name+'.csv')).open() as f:
        rows=list(csv.DictReader(f))
        assert len(rows)==count, name
        if 'address' in rows[0]:
            assert len({r['address'] for r in rows})==count
        if name=='S21-trace':
            assert all(r['arguments_as_transcribed']=='S21 [serial omitted]' for r in rows if r['sender']=='S21' and r['path']=='/Console/Name')
print('Data checks passed')
chrome = os.getenv('CHROME') or shutil.which('google-chrome') or shutil.which('chromium') or '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
if not P(chrome).is_file():
    print('Browser check skipped. Set CHROME to a Chrome or Chromium executable.')
    sys.exit(0)
with tempfile.TemporaryDirectory() as folder:
    tmp=P(folder)
    t=(O/'S-Series-v2.html').read_text()
    test="""
    try{
    function check(ok,name){if(!ok)throw Error(name)}
    check($('result').children.length===74,'rows')
    for(let i=1;i<8;i++){
     $('fam').selectedIndex=i;family();$('n').selectedIndex=1;draw();check(!$('result').innerText.includes('undefined'),'undefined')
     if(i===5)check($('result').innerText.includes('/Control_Groups/1/fader'),'CG')
    }
    $('fam').selectedIndex=1;family();$('n').value=2;$('dyn').selectedIndex=1;draw()
    for(let path of ['/Input_Channels/2/EQ/eq_gain_4','/Input_Channels/2/Dynamics/comp_thresh_3','/channel/2/dyn1/1/threshold','/Input_Channels/2/Channel_Input/phantom'])check($('result').innerText.includes(path),path)
    $('dyn').selectedIndex=0;draw();check($('result').innerHTML.includes('comp_gain/?'),'low gain')
    $('q').value='phantom';draw();check($('result').children.length===1,'search')
    tab(1);check($('events').children.length===D.session.length,'session')
    tab(2);check($('decoded').textContent.includes('Slot 9   →   raw 127'),'meter')
    $('raw').value='/Meters/values 2 -3.5 7';decode();check($('decoded').textContent.includes('incomplete'),'odd')
    tab(3);check($('legacy').srcdoc.includes('Companion'),'legacy');document.title='SUCCESS'
    }catch(e){document.title='FAILED '+e.message}
    """
    (tmp/'check.html').write_text(t.replace('</script></html>',test+'</script></html>'))
    res=subprocess.run([chrome,'--headless','--user-data-dir='+str((tmp/'profile').resolve()),'--dump-dom',(tmp/'check.html').resolve().as_uri()],capture_output=True,text=True)
    if res.returncode or '<title>' not in res.stdout:
        raise RuntimeError(f'{chrome} failed to render (exit {res.returncode}): {res.stderr[-1200:]}')
    title = res.stdout.split('<title>', 1)[1].split('</title>', 1)[0]
    print(title)
    assert title == 'SUCCESS', res.stderr[-500:]
