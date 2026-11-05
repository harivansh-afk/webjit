"""Bounded decision evidence and annotation-only cache replay."""
import json


def apply_labels(endpoint, answers):
    if any(a['target']['kind']=='field' for a in answers):
        endpoint['field_labels']=[]
    for answer in answers:
        kind,key=answer['target']['kind'],answer['target']['key']
        value,prob=answer['answer'],answer['probability']
        if kind=='field':
            endpoint.setdefault('field_labels',[]).append(dict(path=key,semantics=value,probability=prob))
        elif kind=='param':
            endpoint['params'][key].update(semantics=value,probability=prob)
        else:
            endpoint[kind]=value
            endpoint[kind+'_probability']=prob


def bounded_evidence(evidence):
    view=dict(evidence)
    schema=json.dumps(view['schema'])
    if len(schema)>24000:
        view['schema']=dict(json_prefix=schema[:24000],truncated=True,total_characters=len(schema))
    for key in ('template','response_sample'):
        if len(view.get(key,''))>6000:
            view[key]=view[key][:6000]
            view[key+'_truncated']=True
    view['examples']=[dict(q,url=q['url'][:6000],url_truncated=len(q['url'])>6000) for q in view.get('examples',[])[:2]]
    return view


def decision_chunks(pending, evidence, max_characters=100000):
    lengths={eid:len(json.dumps(value))+len(eid)+6 for eid,value in evidence.items()}
    chunk=[];used=set();size=2
    for item in pending:
        eid,q,_=item
        question_size=len(json.dumps(q))+2
        added=question_size+(0 if eid in used else lengths[eid])
        if chunk and (len(chunk)==400 or size+added>max_characters):
            yield chunk
            chunk=[];used=set();size=2
            added=question_size+lengths[eid]
        chunk.append(item);used.add(eid);size+=added
    if chunk:yield chunk
