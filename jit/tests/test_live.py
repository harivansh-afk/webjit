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

    def test_answer_pipeline_uses_only_live_rows_and_no_planner(self):
        import asyncio
        import tempfile
        from pathlib import Path
        from jit.live import LiveAnswer
        eps,records,source,prior=fixture()
        prior[0]['rows'][0]['title']='STALE RECORDING TITLE'
        captured=[]
        class Runner(LiveAnswer):
            async def command(self,args,timeout):return {}
            async def execute(self,src,timeout):
                self.seq+=1
                self.result['programs'].append({'program':src})
                ns=FakeRuntime(records).load(source);out=[]
                ns.update(navigate=lambda url:None,done=out.append)
                exec(src,ns)
                return json.loads(out[0])
            async def decision(self,questions,data,phase,timeout):
                captured.append((phase,data))
                if phase=='term':return {'term':{'choice':'bread'}}
                if phase=='best':
                    self_test.assertGreaterEqual(len(questions[0]['choices']),2)
                    return {'best':{'choice':questions[0]['choices'][0]['value']}}
                return {q['name']:{'probability':.99} for q in questions}
        self_test=self
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);host=root/'example.com';host.mkdir()
            (host/'endpoints.json').write_text(json.dumps(eps))
            (host/'answerability.json').write_text(json.dumps({'candidates':prior}))
            r=asyncio.run(Runner('Find the first bread recipe rating','https://example.com/','http://127.0.0.1:19226',root,'unused',False,root/'audit').run())
        self.assertTrue(r['completed']);self.assertEqual(r['p'],.99)
        self.assertEqual(r['planner_calls'],0);self.assertEqual(r['model_calls'],0)
        self.assertNotIn('STALE RECORDING TITLE',json.dumps(captured))
        self.assertIn('4.8',json.dumps(r['rows']))
        self.assertLessEqual(len(r['candidates']),8)

class SessionReuse(unittest.IsolatedAsyncioTestCase):
    async def test_borrowed_session_never_opens_navigates_or_closes(self):
        import tempfile
        from pathlib import Path
        from jit.live import LiveAnswer
        calls=[]
        class Runner(LiveAnswer):
            async def command(self,args,timeout):calls.append(args);return {}
            async def work(self):await self.open_site()
        with tempfile.TemporaryDirectory() as tmp:
            runner=Runner('goal','https://example.com','unused',Path(tmp),'unused',audit=Path(tmp),session='shared',timeout=12)
            await runner.run()
        self.assertEqual(calls,[])
        self.assertEqual(runner.env['WEBJIT_SESSION'],'shared')

    async def test_open_uses_ten_seconds(self):
        import tempfile
        from pathlib import Path
        from jit.live import LiveAnswer
        calls=[]
        class Runner(LiveAnswer):
            async def command(self,args,timeout):calls.append((args,timeout));return {}
            async def execute(self,source,timeout):return None
        with tempfile.TemporaryDirectory() as tmp:
            runner=Runner('goal','https://example.com','unused',Path(tmp),'unused',audit=Path(tmp))
            await runner.open_site()
        self.assertEqual(calls,[(['open','about:blank'],10)])

class PhraseAcceptedRows(unittest.IsolatedAsyncioTestCase):
    async def test_phrase_uses_saved_live_rows_once_without_browser_work(self):
        import tempfile
        from pathlib import Path
        from unittest.mock import patch
        from jit.live import LiveAnswer,phrase_saved
        called=[]
        async def phrase(runner):
            called.append(runner.result['rows'])
            runner.result.update(model_calls=1,answer='Live fact',input_tokens=5,output_tokens=2)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'result.json'
            result=dict(goal='Report fact',site='https://example.com/',p=.9,accepted=True,completed=True,
                        best_candidate={'function':'list_content','args':[]},rows=[{'fact':'Live fact'}],
                        answer='raw rows',errors=[],wall_s=2,model_calls=0,input_tokens=0,output_tokens=0)
            path.write_text(json.dumps(result))
            with patch.object(LiveAnswer,'phrase_answer',phrase), patch.object(LiveAnswer,'command',side_effect=AssertionError('browser work during phrasing')), patch.object(LiveAnswer,'decision',side_effect=AssertionError('selection during phrasing')):
                output=await phrase_saved(path)
            self.assertEqual(called,[result['rows']])
            self.assertTrue(output['accepted']);self.assertEqual(output['model_calls'],1)
            self.assertEqual(output['rows'],result['rows'])
            self.assertEqual(json.loads(path.read_text())['answer'],'Live fact')
            output['p']=.89;path.write_text(json.dumps(output))
            with self.assertRaisesRegex(ValueError,'accepted live candidate'):await phrase_saved(path)

    async def test_phrase_failure_never_returns_raw_rows_as_an_answer(self):
        import tempfile
        from pathlib import Path
        from unittest.mock import patch
        from jit.live import LiveAnswer,phrase_saved
        async def phrase(runner):
            runner.result['model_calls']=1
            raise TimeoutError('phrase timeout')
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'result.json'
            path.write_text(json.dumps(dict(goal='fact',site='https://example.com/',p=1,accepted=True,
                best_candidate={'function':'list_content','args':[]},rows=[{'fact':'live'}],answer='raw rows',errors=[],wall_s=1)))
            with patch.object(LiveAnswer,'phrase_answer',phrase):output=await phrase_saved(path)
            self.assertFalse(output['accepted']);self.assertFalse(output['completed'])
            self.assertEqual(output['answer'],'');self.assertEqual(output['model_calls'],1)
