"""Goal-ranked links from fresh responses, constrained to observed origins."""
import base64
import io
import json
import re
from urllib.parse import urljoin, urlsplit, unquote
from .ssr import lift_html

STOP = set('go to and the a an of from for on in with find show browse open view read download page document first me that this is are can you get'.split())


def document_goal(goal):
    return bool(re.search(r'\b(open|download|view|read)\b', goal, re.I) and
                re.search(r'\b(document|pdf|form|report|guide|article|paper|manual)\b', goal, re.I))


def ranked_links(rows, goal, base, allowed, limit=3):
    terms = set(re.findall(r'[a-z0-9]+', re.sub(r'https?://\S+', '', goal).lower())) - STOP
    links = []
    def walk(value):
        if isinstance(value, dict):
            for key in ('href', 'url', 'link'):
                if isinstance(value.get(key), str):
                    url = urljoin(base, value[key]); u = urlsplit(url)
                    if u.scheme not in ('http', 'https') or u.username or u.password or f'{u.scheme}://{u.netloc}' not in allowed: continue
                    if re.search(r'/(logout|signout|delete|remove|checkout|cart)(?:[/?.]|$)', u.path, re.I): continue
                    text = ' '.join(str(value.get(k, '')) for k in ('text', 'title', 'name', 'description'))
                    words = set(re.findall(r'[a-z0-9]+', unquote(url+' '+text).lower()))
                    score = len(terms & words) + (2 if document_goal(goal) and u.path.lower().endswith('.pdf') else 0)
                    if score: links.append((score, url, text))
            for x in value.values():
                if isinstance(x, (dict, list)): walk(x)
        elif isinstance(value, list):
            for x in value: walk(x)
    walk(rows)
    seen = set(); result = []
    for score, url, text in sorted(links, key=lambda x: -x[0]):
        if url in seen: continue
        seen.add(url); result.append(dict(url=url, text=text, score=score))
        if len(result) >= limit: break
    return result


def fetch_program(url):
    # Renderer fetch deliberately refuses redirects. Native Agent.fetch returns a UTF-8
    # string, which cannot losslessly carry arbitrary PDF bytes. ArrayBuffer preserves
    # them; CORS/auth/network failures remain failures, never alternate HTTP clients.
    expression = '''(async () => {
      const r = await fetch(URL, {method:'GET', credentials:'include', redirect:'error', signal:AbortSignal.timeout(2500)});
      if (!r.ok) throw Error('document HTTP '+r.status);
      const reader=r.body.getReader(); let chunks=[], size=0;
      while(true) { const v=await reader.read(); if(v.done) break;
        size+=v.value.length; if(size>4194304) {await reader.cancel(); throw Error('document exceeds 4 MiB');} chunks.push(v.value); }
      let binary=''; for(const c of chunks) for(let i=0;i<c.length;i+=8192) binary+=String.fromCharCode(...c.subarray(i,i+8192));
      return {url:r.url, mime:r.headers.get('content-type')||'', base64:btoa(binary)};
    })()'''.replace('URL', json.dumps(url))
    return 'import json\ndone(json.dumps(js('+repr(expression)+')))\n'


def lift_document(response):
    data = base64.b64decode(response['base64'], validate=True)
    if len(data) > 4*1024*1024: raise ValueError('document exceeds 4 MiB')
    if data.startswith(b'%PDF-'):
        from pypdf import PdfReader
        pdf = PdfReader(io.BytesIO(data))
        content = {'text_blocks': [(p.extract_text() or '') for p in list(pdf.pages)[:50]], 'pages': len(pdf.pages)}
    elif 'html' in response.get('mime','').lower():
        content = lift_html(data.decode('utf-8', errors='replace'), response['url'])
    else: raise ValueError('document is neither PDF nor HTML')
    if not any(t.strip() for t in content.get('text_blocks', [])) and not content.get('tables'):
        raise ValueError('document has no readable content')
    return dict(fetched_document=response['url'], content=content)
