"""Create a single HTML release that also works offline via file://."""
import base64,os,subprocess,sys
from pathlib import Path
from html import escape

root = Path(__file__).resolve().parent
web = root / 'web'

def b64(path):
    return base64.b64encode((web/path).read_bytes()).decode()

def bundle():
    html=(web/'index.html').read_text(encoding='utf-8')
    css=(web/'style.css').read_text(encoding='utf-8')
    js=subprocess.check_output([os.environ.get('ESBUILD','esbuild'), 'main.js','--bundle','--format=iife','--target=es2020','--minify','--charset=utf8'], cwd=web).decode()
    for file,mime in [('assets/oswald.ttf','font/ttf'),('assets/after-hours.png','image/png')]:
        uri='data:'+mime+';base64,'+b64(file)
        if mime=='image/png':
            # Use a short blob URL. A full data URI exceeds the limit on CSS custom properties.
            js=('globalThis.OMT_COVER=URL.createObjectURL(new Blob([Uint8Array.from(atob("'
                + b64(file) + '"),c=>c.charCodeAt(0))],{type:"image/png"}));\n'
                + 'document.documentElement.style.setProperty("--cover","url("+globalThis.OMT_COVER+")");\n'
                + js)
            css=css.replace('url('+file+')','var(--cover)')
        css=css.replace(file,uri)
    js='globalThis.ONE_MORE_WASM="'+b64('engine.wasm')+'";\n'+js
    notices=[web/'three-LICENSE.txt',web/'assets/ofl-oswald.txt',root/'DEPENDENCIES.txt']
    notes='\n'.join(escape(p.read_text(encoding='utf-8')) for p in notices if p.exists())
    html=html.replace('<link rel="stylesheet" href="style.css">','<style>'+css+'</style>')
    html=html.replace('<script type="module" src="main.js"></script>','<pre hidden>'+notes+'</pre>\n<script>'+js.replace('</script','<\\/script')+'</script>')
    out=Path(sys.argv[1] if len(sys.argv)>1 else 'One-More-Take.html')
    out.write_text(html, encoding='utf-8')
    print('Wrote',out,out.stat().st_size)
if __name__=='__main__':bundle()
