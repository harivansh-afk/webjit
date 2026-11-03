"""Learn cursor hand-offs and increasing-size pagination from paired observations."""
import json
from urllib.parse import parse_qs,urlsplit


def leaves(value,path=()):
    if isinstance(value,dict):
        for k,v in value.items():yield from leaves(v,path+(k,))
    elif not isinstance(value,list):yield list(path),value


def at(value,path):
    for k in path:
        if not isinstance(value,dict):return None
        value=value.get(k)
    return value


def request_values(e,request):
    query=parse_qs(urlsplit(request['url']).query,keep_blank_values=True)
    try:body=json.loads(request.get('post_data') or '{}').get('variables',{})
    except (ValueError,AttributeError):body={}
    values=[]
    for p in e['params']:
        v=body.get(p['name']) if p['location']=='body' else query.get(p['name'],[p['example']])[0] if p['location']=='query' else p['example']
        if p['type']=='int':v=int(v)
        if p['type']=='float':v=float(v)
        if p['type']=='bool' and isinstance(v,str):v=v=='true'
        values.append(v)
    return values


def infer(e,row_path):
    if 'pagination_observations' not in e and (e.get('pagination') or {}).get('observed'):
        return dict(e['pagination'])
    observations=e.get('pagination_observations',[])
    pairs=[(request_values(e,o['request']),o['response']) for o in observations]
    candidates=[]
    for i,p in enumerate(e['params']):
        candidates.append((i,[],p['name']))
        if p['type']=='dict':
            candidates.extend((i,path,path[-1]) for path,_ in leaves(p['example']) if path)
    for i,subpath,name in candidates:
        if not any(s in name.lower().replace('_','') for s in ('cursor','after','pagetoken','continuation','startkey')):continue
        for (av,ar),(bv,br) in zip(pairs,pairs[1:]):
            old=at(av[i],subpath);new=at(bv[i],subpath)
            if new is None or new==old:continue
            # Other request parameters must be unchanged to establish pagination.
            def mask(vals):
                vals=json.loads(json.dumps(vals));item=vals
                for k in [i]+subpath[:-1] if subpath else []:item=item[k]
                if subpath:item[subpath[-1]]=None
                else:vals[i]=None
                return vals
            if mask(av)!=mask(bv):continue
            paths=[p for p,v in leaves(ar) if p and v==new and any(s in p[-1].lower() for s in ('cursor','token','next','key'))]
            if paths:return dict(mode='cursor',param_index=i,param_path=subpath,response_path=paths[0],observed=True)
    pages=[(i,p) for i,p in enumerate(e['params']) if p.get('semantics')=='page' and p['type']=='int' and not any(k in p['name'].lower() for k in ('size','limit'))]
    sizes=[(i,p) for i,p in enumerate(e['params']) if p['type']=='int' and (p.get('semantics')=='size' or any(k in p['name'].lower() for k in ('size','limit')))]
    if pages:
        i,p=pages[0]
        return dict(mode='offset' if p['name'].lower() in ('offset','start','from') else 'page',param_index=i,
                    size_index=sizes[0][0] if sizes else None,observed=len({v[i] for v,_ in pairs})>1)
    for i,p in sizes:
        for (av,ar),(bv,br) in zip(pairs,pairs[1:]):
            if bv[i]<=av[i] or any(x!=y for j,(x,y) in enumerate(zip(av,bv)) if j!=i):continue
            a,b=at(ar,row_path),at(br,row_path)
            if isinstance(a,list) and isinstance(b,list) and a and len(b)>len(a) and b[:len(a)]==a:
                return dict(mode='growing_size',param_index=i,increment=bv[i]-av[i],observed=True)
    return None
