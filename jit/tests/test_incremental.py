import json
import pytest
from unittest.mock import patch
from jit.ingest import compile_host, ingest
from jit.arguments import goal_values, argument_questions, argument_candidates, detail_candidates
from jit.generate import generate
from test_compiler import record, labelled


def fake_label(endpoints, audit):
    for e in endpoints:
        e.update(data=True, safe=True, safe_probability=.99, semantics='detail')
    return dict(answers=[dict(endpoint=e['id'],target=dict(kind=kind,key=None),answer=e[kind],probability=.99)
                         for e in endpoints for kind in ('semantics','data','safe')],batches=[])


def test_initial_readiness_requires_complete_atlas(tmp_path):
    from jit.ingest import atomic
    observed = []
    def publish(path, text):
        atomic(path, text)
        if (tmp_path / 'sdk.py').exists():
            endpoints = json.loads((tmp_path / 'endpoints.json').read_text())
            assert endpoints and (tmp_path / 'sdk.monty.py').is_file()
            assert (tmp_path / 'labels.json').is_file()
            assert endpoints[0]['function'] in (tmp_path / 'sdk.py').read_text()
            observed.append(path.name)
    with patch('jit.ingest.label', side_effect=fake_label), patch('jit.ingest.atomic', side_effect=publish):
        compile_host([record()], tmp_path)
    assert observed == ['sdk.py']


def test_incremental_route_keeps_html_and_json_distinct(tmp_path):
    html = record('/article')
    html['request']['resource_type'] = 'Document'
    html['response'].update(mime='text/html', body='<main><h1>Article</h1></main>')
    with patch('jit.ingest.label', side_effect=fake_label) as label:
        compile_host([record('/article')], tmp_path)
        before = json.loads((tmp_path / 'endpoints.json').read_text())[0]
        compile_host([record('/article'), html], tmp_path)
        assert len(label.call_args.args[0]) == 1
    endpoints = json.loads((tmp_path / 'endpoints.json').read_text())
    assert {e['response_format'] for e in endpoints} == {'json', 'html-lift'}
    assert len({e['id'] for e in endpoints}) == 2
    assert next(e for e in endpoints if e['id'] == before['id'])['function'] == before['function']


def test_incremental_names_and_labels(tmp_path):
    with patch('jit.ingest.label', side_effect=fake_label) as label:
        compile_host([record('/api/items/1')], tmp_path)
        before=json.loads((tmp_path/'endpoints.json').read_text())
        compile_host([record('/api/items/2'),record('/other/items/3')], tmp_path)
        assert len(label.call_args.args[0]) == 1
        after=json.loads((tmp_path/'endpoints.json').read_text())
        old=next(e for e in after if e['id']==before[0]['id'])
        assert old['function']==before[0]['function']
        assert len(after)==2 and len({e['function'] for e in after})==2
        assert len(old['examples'])==2
        compile_host([record('/api/items/2')],tmp_path)
        assert label.call_args.args[0]==[]


def test_hosts_and_failed_run_recordings(tmp_path):
    source=tmp_path/'failed-run'/'requests.jsonl';source.parent.mkdir()
    other=record();other['origin']='https://second.example'
    source.write_text('\n'.join(json.dumps(r) for r in [record(),other]))
    with patch('jit.ingest.label', side_effect=fake_label):ingest(source,tmp_path/'atlas')
    assert len(list((tmp_path/'atlas').glob('*/recordings/*.jsonl')))==0
    assert all(r['status']=='ok' for r in json.loads(source.with_name('atlas.json').read_text()))


def test_typed_goal_arguments():
    endpoints=labelled([record()]);generate(endpoints)
    goal='Find "New York" books on 2026-11-04 with price 25'
    assert {'New York','2026-11-04','25'} <= set(goal_values(goal))
    assert {'New Delhi','July 5, 2027'} <= set(goal_values("Visit 'New Delhi' on July 5, 2027"))
    qs, bindings=argument_questions(endpoints,goal)
    name=next(q['name'] for q in qs if q['name'].endswith('_2'))
    result=argument_candidates(endpoints,bindings,{name:{'choice':'"New York"'}})
    assert result[0]['args'][2]=='New York'


def test_live_href_and_id_edges():
    endpoints=labelled([record('/api/items/1')]);e=endpoints[0];e['semantics']='detail';e['params'][0]['semantics']='id';generate(endpoints)
    assert detail_candidates({'rows':[{'href':'/api/items/42'}]},endpoints)[0]['args']==[42]
    assert detail_candidates({'rows':[{'id':43}]},endpoints)[0]['args']==[43]
    assert detail_candidates({'rows':[{'href':'https://evil.example/api/items/42'}]},endpoints)==[]


def test_failed_compile_retries_prior_recording(tmp_path):
    atlas=tmp_path/'atlas'
    first=tmp_path/'run-1'/'requests.jsonl';first.parent.mkdir()
    first.write_text(json.dumps(record('/api/items/1'))+'\n')
    with patch('jit.ingest.label', side_effect=RuntimeError('temporary failure')), pytest.raises(RuntimeError, match='raw recording retained'):
        ingest(first,atlas)
    assert first.exists()
    second=tmp_path/'run-2'/'requests.jsonl';second.parent.mkdir()
    second.write_text(json.dumps(record('/other/items/2'))+'\n')
    with patch('jit.ingest.label',side_effect=fake_label):ingest(second,atlas)
    eps=json.loads((atlas/'example.com/endpoints.json').read_text())
    examples=[q['url'] for e in eps for q in e['examples']]
    assert 'https://example.com/api/items/1' in examples
    assert 'https://example.com/other/items/2' in examples


def test_href_query_identifier():
    endpoints=labelled([record('/api/item?id=1')]);e=endpoints[0];e['semantics']='detail';e['params'][0]['semantics']='id';generate(endpoints)
    assert detail_candidates({'rows':[{'href':'/api/item?id=42'}]},endpoints)[0]['args']==[42]
    assert detail_candidates({'rows':[{'href':'/api/item?id=wrong-type'}]},endpoints)==[]


def test_label_cache_uses_evidence_hash(tmp_path):
    from copy import deepcopy
    from jit.label import label
    from jit.template import templates
    endpoint=templates([record()])
    with patch('jit.label._label_remote',side_effect=fake_label) as remote:
        first=deepcopy(endpoint);label(first,tmp_path)
        second=deepcopy(endpoint);label(second,tmp_path)
        assert remote.call_count==1 and second[0]['data'] is True
        changed=templates([record(value={'different':'new evidence'})]);label(changed,tmp_path)
        assert remote.call_count==2


def test_html_lift_is_a_live_candidate():
    from jit.live import live_candidates
    row=record('/article')
    row['request']['resource_type']='Document'
    row['response'].update(mime='text/html',body='<main><h1>Example</h1><p>A readable article.</p></main>')
    endpoints=labelled([row]);generate(endpoints)
    assert endpoints[0]['response_format']=='html-lift'
    assert live_candidates(endpoints,[],'Read the article')[0]['function']==endpoints[0]['function']


def test_query_type_tracks_all_observations():
    from jit.template import templates
    endpoints=templates([record('/api/items?q=1'),record('/api/items?q=common:489187:shein:us_en:ios')])
    assert endpoints[0]['params'][0]['type']=='str'


def test_cached_labels_preserve_fresh_parameter_types(tmp_path):
    from copy import deepcopy
    from jit.label import label
    from jit.template import templates
    endpoints=templates([record('/api/items?q=1')])
    with patch('jit.label._label_remote',side_effect=fake_label):
        label(deepcopy(endpoints),tmp_path)
        endpoints[0]['params'][0]['type']='str'
        label(endpoints,tmp_path)
        assert endpoints[0]['params'][0]['type']=='str'


def test_signed_and_grouped_goal_numbers():
    assert {'-5','25000'} <= set(goal_values('Between -5 and 25,000 dollars'))


def test_label_evidence_and_batches_are_bounded():
    from jit.label_support import bounded_evidence, decision_chunks
    raw=dict(schema={'properties':{str(i):{'type':'string'} for i in range(10000)}},template='/api',examples=[],response_sample='rows')
    view=bounded_evidence(raw)
    assert view['schema']['truncated'] is True
    assert len(json.dumps(view))<30000
    evidence={str(i):view for i in range(20)}
    pending=[(str(i),{'name':str(i)+'_'+str(j),'instructions':'classify'},('field',j)) for i in range(20) for j in range(100)]
    chunks=list(decision_chunks(pending,evidence))
    assert [item for chunk in chunks for item in chunk]==pending
    for chunk in chunks:
        payload={'input':{eid:evidence[eid] for eid,_,_ in chunk},'questions':[q for _,q,_ in chunk]}
        assert len(chunk)<=400 and len(json.dumps(payload))<100100


def test_existing_parameter_type_can_broaden_without_renaming(tmp_path):
    with patch('jit.ingest.label',side_effect=fake_label):
        compile_host([record('/api/items?q=1')],tmp_path)
        before=json.loads((tmp_path/'endpoints.json').read_text())[0]
        compile_host([record('/api/items?q=text')],tmp_path)
        after=json.loads((tmp_path/'endpoints.json').read_text())[0]
        assert after['function']==before['function']
        assert after['params'][0]['python_name']==before['params'][0]['python_name']
        assert after['params'][0]['type']=='str'


def test_manual_compile_merges_existing_atlas(tmp_path):
    from jit.pipeline import compile_all
    inputs=tmp_path/'input';inputs.mkdir()
    source=inputs/'example.com.jsonl'
    with patch('jit.ingest.label',side_effect=fake_label):
        source.write_text(json.dumps(record('/api/items/1'))+'\n')
        compile_all(inputs,tmp_path/'output',tmp_path/'atlas')
        source.write_text(json.dumps(record('/other/items/2'))+'\n')
        compile_all(inputs,tmp_path/'output',tmp_path/'atlas')
    endpoints=json.loads((tmp_path/'atlas/example.com/endpoints.json').read_text())
    assert len(endpoints)==2
    assert (tmp_path/'output/example.com/endpoints.json').read_text()==(tmp_path/'atlas/example.com/endpoints.json').read_text()


def test_completed_endpoint_labels_survive_later_api_failure(tmp_path):
    from copy import deepcopy
    import os
    import httpx
    from jit.label import label
    from jit.template import templates
    endpoints=templates([record('/first?q=one'),record('/second?q=two')])
    original=deepcopy(endpoints)
    calls=[]
    def post(url,headers,json):
        calls.append(json)
        if len(calls)==2:raise RuntimeError('later endpoint failed')
        answers=[]
        for q in json['questions']:
            if q['type']=='predicate':answers.append(dict(name=q['name'],type='predicate',probability=.99))
            else:
                value=q['choices'][-1]['value']
                answers.append(dict(name=q['name'],type='choice',choice=value,probabilities=[dict(value=value,probability=.99)]))
        return httpx.Response(200,json=dict(answers=answers,usage={}),request=httpx.Request('POST',url))
    def chunks(pending,evidence):
        return [[item for item in pending if item[0]==e['id']] for e in endpoints]
    with patch.dict(os.environ,OPENAI_API_KEY='unit-test-only'),patch('jit.label.httpx.Client') as client,patch('jit.label.decision_chunks',side_effect=chunks):
        client.return_value.__enter__.return_value.post.side_effect=post
        try:label(endpoints,tmp_path)
        except RuntimeError:pass
        else:raise AssertionError('expected second endpoint failure')
    with patch('jit.label._label_remote') as remote:
        label([original[0]],tmp_path)
        remote.assert_not_called()
        assert original[0]['data'] is True
