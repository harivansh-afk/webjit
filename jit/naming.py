"""Deterministic planner-facing names and bounded recording evidence."""
import re
from urllib.parse import urlsplit


def words(text):
    text=re.sub(r'([a-z])([A-Z])',r'\1_\2',text)
    return [x.lower() for x in re.findall(r'[A-Za-z][A-Za-z0-9]*',text)]


def noun(e):
    op=(e.get('graphql') or {}).get('operationName')
    if not op:
        op=next((p.get('example') for p in e['params'] if p['name']=='operationName'),None)
    skip={'api','apis','v1','v2','v3','v4','www','com','org','get','query','search','find','suggestion','suggest','detail','list','json','html','en','us','x'}
    parts=[p for p in e['template'].split('?')[0].split('/') if p and '{' not in p]
    tokens=words(str(op)) if op else []
    if not tokens:
        # Prefer the resource immediately before a path parameter, not a detail slug.
        segments=e['template'].split('?')[0].split('/')
        resources=[segments[i-1] for i,p in enumerate(segments) if '{' in p and i and segments[i-1]]
        usable=[p for p in parts if not re.search(r'\d',p) and not (re.search('[a-z]',p) and re.search('[A-Z]',p) and len(p)<12)]
        resource=next((r for r in reversed(resources) if words(r) and any(w not in skip for w in words(r))),None)
        tokens=words(resource) if resource else words(usable[-1]) if usable else []
    tokens=[t for t in tokens if t not in skip and not re.fullmatch(r'[a-f0-9]{8,}',t)]
    if not tokens:
        paths=[x['path'] for x in e.get('field_labels',[]) if x.get('semantics') in ('title','id')]
        tokens=next(([x for x in words(str(p[-2])) if x not in skip] for p in paths if len(p)>1 and p[-2]!='*'),[])
    if not tokens or tokens in (['collection'],['d'],['v']):
        for field in e.get('field_labels',[]):
            path=field['path']
            if field.get('semantics') in ('title','id') and '*' in path:
                parent=path[path.index('*')-1]
                if len(parent)>2: tokens=words(parent);break
    tokens=[t for t in tokens if len(t)>1 and not re.search(r'\d',t)]
    return '_'.join(tokens[:5]) or 'content'


def parameter(p,resource):
    sem=p.get('semantics','other')
    if p['name'] in ('q','query','searchTerm','searchQuery'):return 'q'
    if sem=='query':return 'q' if p['name'].startswith('path_') else p['name']
    if sem in ('page','size','sort','filter','token'):return sem
    if sem=='id':return resource.removesuffix('s')+'_id'
    if p['name'].startswith('path_') and resource!='content':
        singular=resource[:-3]+'y' if resource.endswith('ies') else resource.removesuffix('s')
        return singular+'_id' if p.get('type') in ('int','float') else singular
    return p['name']


def documentation(e,cls,rows):
    lines=[f"{e.get('semantics','Read').capitalize()} {e['noun'].replace('_',' ')} from {e['method']} {e['template']}."]
    for p in e['params']:
        lines.append(f"{p['python_name']}: {p.get('semantics','other')} ({p['location']} {p['name']}); example {repr(p.get('example'))[:300]}")
    lines.append(f'Returns {cls} rows:')
    row=rows[0] if isinstance(rows,list) and rows else rows
    for f in e['row_fields']:
        value=row
        for k in f['path']:value=value.get(k) if isinstance(value,dict) else None
        lines.append(f"  {f['name']} ({f['type']}; raw {'.'.join(f['path']) or '$'}): {repr(value)[:300]}")
    actions=e.get('actions',[]) or [a for a in e.get('triggered_by',[]) if a!='null']
    if actions:lines.append('Observed UI action: '+repr(actions[:3])[:600])
    else:lines.append('Observed UI action: unavailable (page traffic).')
    return '\n'.join(lines)
