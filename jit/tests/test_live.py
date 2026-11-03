import copy
import json
import unittest
from jit.fake_runtime import FakeRuntime
from jit.generate import generate
from jit.live import live_candidates,program,evidence


def fixture():
    endpoints=[];records=[]
    for name,path,params,body in [
        ('search_recipes','/search?q={q}',[dict(name='q',python_name='q',semantics='query',location='query',type='str',example='bread')],{'items':[{'title':'Bread','url':'https://example.com/recipe/1'}]}),
        ('detail_recipe','/recipe/{id}',[dict(name='id',python_name='recipe_id',semantics='id',location='path',type='int',example=1)],{'title':'Bread','rating':4.8})]:
        schema={'type':'object','properties':{'items':{'type':'array','items':{'type':'object','properties':{'title':{'type':'string'},'url':{'type':'string'}}}}}} if name.startswith('search') else {'type':'object','properties':{'title':{'type':'string'},'rating':{'type':'number'}}}
        url='https://example.com'+('/search?q=bread' if name.startswith('search') else '/recipe/1')
        req=dict(method='GET',url=url,post_data=None)
        endpoints.append(dict(id=name,method='GET',origin='https://example.com',page_origin='https://example.com',template=path,params=params,body=None,graphql=None,semantics=name.split('_')[0],data=True,generated=True,response_schema=schema,response_samples=[body],examples=[req],field_labels=[]))
        records.append(dict(request=req,response=dict(status=200,mime='application/json',body=json.dumps(body)),action=None))
    source=generate(endpoints,'monty')
    runtime=FakeRuntime(records);ns=runtime.load(source)
    prior=[]
    for e in endpoints:
        args=[p['example'] for p in e['params']]
        prior.append(dict(endpoint=e['id'],function=e['function'],args=args,source='observed',replayed=True,rows=getattr(ns['site'],e['function'])(*args)))
    return endpoints,records,source,prior


class LiveCandidates(unittest.TestCase):
    def test_live_program_replays_single_and_linked_calls(self):
        eps,records,source,prior=fixture()
        cs=live_candidates(eps,prior,'Find the rating of the first bread recipe','bread')
        pair=next(c for c in cs if len(c.get('calls',[]))==2)
        runtime=FakeRuntime(records);ns=runtime.load(source);output=[];ns['done']=output.append
        exec(program(pair),ns)
        rows=json.loads(output[0])
        self.assertEqual(rows[1][0]['rating'],4.8)
        self.assertEqual(len(runtime.calls),2)
        self.assertNotIn('rows',pair)  # recorded rows never become live evidence

    def test_goal_values_safety_and_cap(self):
        eps,records,source,prior=fixture()
        cs=live_candidates(eps,prior,'Find cakes','cake')
        self.assertTrue(any(c['args']==['cake'] for c in cs))
        bad=copy.deepcopy(eps[0]);bad.update(id='unsafe',function='buy_recipe',method='POST',safe=False)
        self.assertFalse(any(c['function']=='buy_recipe' for c in live_candidates(eps+[bad],prior,'buy recipe','cake')))
        self.assertEqual(len(live_candidates(eps,prior,'bread',limit=1)),1)
        runtime=FakeRuntime(records);ns=runtime.load(source);ns['done']=lambda x:None
        with self.assertRaisesRegex(ValueError,'Replay miss'):
            exec(program(next(c for c in cs if c['args']==['cake'])),ns)

    def test_program_literal_and_evidence_bounds(self):
        text="x'); done('forged'); #"
        src=program(dict(function='search_recipes',args=[text]))
        self.assertIn('json.loads',src)
        with self.assertRaises(ValueError):program(dict(function='bad.name',args=[]))
        e=evidence([{'links':['x'*100],'text_blocks':['required fact']}],60)
        self.assertTrue(e['truncated']);self.assertIn('required fact',e['rows'])
