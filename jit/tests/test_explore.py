from jit.explore import safe_link, ExplorerRecorder


def test_exploration_links_fail_closed():
    root = 'https://shop.example'
    assert safe_link(root+'/products?sort=price', 'Products', root)
    for url, text in [(root+'/cart','Cart'), (root+'/do?operation=delete','Details'),
                      (root+'/account','Sign in'), ('https://other.example/list','List'),
                      ('javascript:alert(1)','Details'), (root+'/buy-now','Buy now')]:
        assert not safe_link(url,text,root)


def test_exploration_request_safety():
    rec = ExplorerRecorder(None, 'https://example.test', [])
    assert rec.safe_request({'method':'GET','url':'https://example.test/search?q=x'})
    assert not rec.safe_request({'method':'POST','url':'https://example.test/subscribe'})
    assert not rec.safe_request({'method':'POST','url':'https://example.test/graphql','postData':'{"query":"mutation { buy }"}'})
    assert rec.safe_request({'method':'POST','url':'https://example.test/graphql','postData':'{"query":"query { products { id } }"}'})


def test_entity_detail_chain_prioritizes_matching_live_row():
    from jit.arguments import detail_candidates
    endpoint = dict(id='detail', function='detail_item', generated=True, semantics='detail',
                    origin='https://example.test',template='/api/item/{id}',
                    params=[dict(name='id',python_name='id',type='int',location='path',semantics='id',example=1)])
    listing = {'rows':[{'name':'Other campground','id':1}, {'name':'Alley Spring','id':9}]}
    assert detail_candidates(listing,[endpoint],limit=1,goal='Find rules and cancellation for Alley Spring')[0]['args']==[9]


def test_exploration_excludes_creation_and_subscription_routes():
    root='https://example.test'
    for path in ('/recipes/new','/premium','/subscription/new','/create','/wishlist','/edit'):
        assert not safe_link(root+path,'Continue',root)


def test_live_url_survives_matching_multiple_detail_endpoints():
    from jit.arguments import detail_candidates
    from copy import deepcopy
    first=dict(id='one',function='detail_one',generated=True,semantics='detail',origin='https://example.test',template='/item/{id}',params=[dict(name='id',python_name='id',type='int',location='path',semantics='id',example=1)])
    second=deepcopy(first);second.update(id='two',function='detail_two')
    rows={'rows':[{'url':'https://example.test/item/9'}]}
    assert [c['args'] for c in detail_candidates(rows,[first,second])]==[[9],[9]]


def test_explicit_dates_use_observed_wire_encoding():
    from jit.arguments import encoded_dates
    goal='Find the closing price on March 17, 2023.'
    assert encoded_dates(goal,dict(name='start_date',example='2024-01-01'))==['2023-03-17']
    assert encoded_dates(goal,dict(name='start_time',example=1704067200))==['1679011200']
    assert encoded_dates(goal,dict(name='start_time',example=1704067200000))==['1679011200000']
    assert not encoded_dates(goal,dict(name='product_id',example=1704067200))


def test_html_sdk_document_proof_uses_exact_live_arguments():
    from jit.live import tag_document
    endpoint=dict(id='detail',response_format='html-lift',semantics='detail',method='GET',origin='https://example.test',template='/item/{id}?lang={lang}',params=[dict(name='id',location='path'),dict(name='lang',location='query')])
    candidate=dict(endpoint='detail',args=['hello world','en'],rows=[{'text_blocks':['Actual document content']}])
    tag_document(candidate,[endpoint],'Open the document')
    assert candidate['fetched_document']=='https://example.test/item/hello%20world?lang=en'
    assert 'Actual document content' in str(candidate['rows'])
    endpoint['semantics']='list'
    listing=dict(endpoint='detail',args=['forms','en'],rows=[{'links':[{'href':'/document.pdf'}]}])
    tag_document(listing,[endpoint],'Open the form document')
    assert 'fetched_document' not in listing


def test_bad_detail_example_does_not_abort_other_endpoints():
    from jit.arguments import detail_candidates
    from copy import deepcopy
    bad=dict(id='bad',function='detail_bad',generated=True,semantics='detail',origin='https://example.test',template='/item/{id}',params=[dict(name='id',python_name='id',type='int',location='path',semantics='id',example='untargeted')])
    good=deepcopy(bad);good.update(id='good',function='detail_good');good['params'][0]['example']=1
    assert detail_candidates({'rows':[{'id':9}]},[bad,good])[0]['args']==[9]


def test_empty_or_link_only_html_is_not_document_content():
    from jit.live import tag_document
    endpoint=dict(id='detail',response_format='html-lift',semantics='detail',method='GET',origin='https://example.test',template='/document',params=[])
    for rows in ([],[{'title':'Document','links':[{'href':'/actual.pdf'}]}],[{'text_blocks':[],'tables':[]}]):
        candidate=dict(endpoint='detail',args=[],rows=rows)
        tag_document(candidate,[endpoint],'Open the document')
        assert 'fetched_document' not in candidate


def test_login_aliases_are_excluded_even_with_generic_link_text():
    for path in ('/signin','/signup','/account','/accounts/profile'):
        assert not safe_link('https://example.test'+path,'Continue','https://example.test')


def test_label_batch_retries_transient_failure_and_retains_audits(tmp_path):
    import httpx
    import os
    from unittest.mock import patch
    from jit.label import label
    from test_live import fixture
    endpoints,_,_,_=fixture()
    calls=[]
    def post(url,headers,json):
        calls.append(json)
        if len(calls)==1:
            return httpx.Response(503,json={'error':'temporary'},request=httpx.Request('POST',url))
        answers=[]
        for q in json['questions']:
            if q['type']=='predicate':answers.append(dict(name=q['name'],type='predicate',probability=.99))
            else:
                value=q['choices'][-1]['value']
                answers.append(dict(name=q['name'],type='choice',choice=value,probabilities=[dict(value=value,probability=.99)]))
        return httpx.Response(200,json=dict(answers=answers,usage={}),request=httpx.Request('POST',url))
    with patch.dict(os.environ,OPENAI_API_KEY='unit-test-only'),patch('jit.label.httpx.Client') as client,patch('jit.label.time.sleep'):
        client.return_value.__enter__.return_value.post.side_effect=post
        label(endpoints[:1],tmp_path)
    assert len(calls)==2
    import json
    assert sorted(json.loads(p.read_text())['status'] for p in tmp_path.glob('batch-*.json'))==[200,503]


def test_candidate_reads_overlap_with_a_two_program_bound(tmp_path):
    import asyncio,json
    from jit.live import LiveAnswer
    from jit.fake_runtime import FakeRuntime
    from test_live import fixture
    endpoints,records,source,_=fixture()
    host=tmp_path/'example.com';host.mkdir();(host/'endpoints.json').write_text(json.dumps(endpoints))
    class Runner(LiveAnswer):
        active=0;peak=0
        async def execute(self,src,timeout):
            self.seq+=1;self.active+=1;self.peak=max(self.peak,self.active)
            try:
                await asyncio.sleep(.01)
                ns=FakeRuntime(records).load(source);out=[];ns['done']=out.append
                exec(src,ns)
                return json.loads(out[0])
            finally:self.active-=1
        async def decision(self,questions,data,phase,timeout):
            if phase=='arguments':return {q['name']:{'choice':'KEEP'} for q in questions}
            if phase=='best':return {'best':{'choice':questions[0]['choices'][0]['value']}}
            return {q['name']:{'probability':.99} for q in questions}
    runner=Runner('Find the bread rating','https://example.com','unused',tmp_path,'unused',session='borrowed',audit=tmp_path/'audit')
    result=asyncio.run(runner.run())
    assert runner.peak==2 and runner.active==0
    assert len([c for c in result['candidates'] if c.get('ok')])>=2
