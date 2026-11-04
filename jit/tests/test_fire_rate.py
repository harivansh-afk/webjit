import base64
import copy
import json
from jit.fake_runtime import recorded_args
from jit.links import document_goal, ranked_links, lift_document
from jit.arguments import argument_questions, detail_candidates
from jit.detail_capture import detail_link
from test_live import fixture


def test_invalid_recorded_integer_does_not_abort_other_candidates():
    eps, records, _, _ = fixture()
    bad = copy.deepcopy(records[1]); bad['request']['url'] = 'https://example.com/recipe/untargeted'
    assert recorded_args(eps[1], [bad, records[1]]) == [1]
    assert recorded_args(eps[1], [bad]) == [1]


def test_sort_and_filter_options_preserve_wire_values():
    eps, _, _, _ = fixture(); e = eps[0]
    e['params'] = [dict(name='sort', type='str', example='MOST_RECENT', semantics='sort'),
                   dict(name='cat', type='str', example='apa', semantics='filter')]
    e['examples'] = [dict(url='https://example.com/search?sort=MOST_HELPFUL&cat=apa')]
    questions, bindings = argument_questions(eps[:1], 'Browse apartments sorted by most helpful')
    choices = [v for _, _, options in bindings.values() for v in options.values()]
    assert 'MOST_HELPFUL' in choices and 'apa' in choices
    assert len(questions) == 2
    e['examples'] = []
    _, bindings = argument_questions(eps[:1], 'Open the most helpful 5-star reviews')
    sort_options = next(options for _, index, options in bindings.values() if index == 0)
    assert 'MOST_HELPFUL' in sort_options.values()
    assert 'MOST_HELPFUL_5_STAR' not in sort_options.values()
    assert 'most helpful' not in sort_options.values()


def test_literal_detail_url_is_a_valid_live_edge():
    eps, _, _, _ = fixture(); detail = eps[1]
    detail.update(template='/recipe/bread', params=[])
    assert detail_candidates({'rows':[{'url':'https://example.com/recipe/bread'}]}, eps)[0]['args'] == []
    assert not detail_candidates({'rows':[{'url':'https://evil.example/recipe/bread'}]}, eps)


def test_document_links_require_content_and_observed_origin():
    rows = [{'text':'Form 8843 2022', 'href':'https://irs.example/f8843--2022.pdf'},
            {'text':'Form 8843 2022', 'href':'https://evil.example/form.pdf'}]
    goal = 'Open the form 8843 for tax year 2022'
    assert document_goal(goal)
    assert not document_goal('Find a link to the form')
    links = ranked_links(rows, goal, 'https://irs.example/', {'https://irs.example'})
    assert len(links) == 1 and links[0]['url'].endswith('2022.pdf')
    response = {'url': links[0]['url'], 'mime':'text/html', 'base64':base64.b64encode(b'<main><p>Form 8843, tax year 2022</p></main>').decode()}
    assert '2022' in str(lift_document(response)['content'])
    import pytest
    response['base64'] = base64.b64encode(b'<html><body></body></html>').decode()
    with pytest.raises(ValueError, match='no readable content'): lift_document(response)


def test_cold_capture_uses_only_observed_unvisited_detail():
    eps, records, _, _ = fixture()
    records[1]['request']['resource_type'] = 'Document'
    assert detail_link(records[:1], 'Go to https://example.com and find bread ingredients') == ('https://example.com', 'https://example.com/recipe/1')
    assert detail_link(records, 'Go to https://example.com and find bread ingredients') is None
    assert detail_link(records[:1], 'Go to https://example.com and find bread') is None


def test_failed_document_fetch_cannot_accept_even_with_positive_grader(tmp_path):
    import asyncio
    from jit.live import LiveAnswer
    from jit.fake_runtime import FakeRuntime
    eps, records, source, _ = fixture()
    host = tmp_path/'example.com'; host.mkdir()
    (host/'endpoints.json').write_text(json.dumps(eps))
    class Runner(LiveAnswer):
        async def execute(self, src, timeout):
            if 'js(' in src: raise RuntimeError('document fetch blocked')
            self.seq += 1
            ns = FakeRuntime(records).load(source); result = []
            ns['done'] = result.append
            exec(src, ns)
            return json.loads(result[0])
        async def decision(self, questions, data, phase, timeout):
            if phase == 'arguments': return {q['name']: {'choice':'KEEP'} for q in questions}
            if phase == 'best': return {'best': {'choice':'c0'}}
            return {q['name']: {'probability':1.0} for q in questions}
    result = asyncio.run(Runner('Open the bread recipe document', 'https://example.com', 'unused', tmp_path, 'unused',
                               session='borrowed',audit=tmp_path/'audit').run())
    assert not result['accepted'] and result['p'] == 0
    assert result['link_errors']


def test_detail_selection_retains_result_names_not_in_goal():
    from jit.detail_capture import detail_options
    row=dict(origin='https://example.com',request=dict(url='https://example.com/top-buys',method='GET',resource_type='Document'),response=dict(status=200,mime='text/html',body='<main><h1>Top buys</h1><h2>1. Renault 5</h2><a href="/renault/5">Read our Renault 5 review</a><a href="/top-buys#first">Top buys</a></main>'))
    options=detail_options([row],'Go to https://example.com and find ownership cost of the first car in top buys')
    assert len(options)==1 and options[0]['url']=='https://example.com/renault/5'
    assert options[0]['page']['headings']==['Top buys','1. Renault 5']


def test_open_requires_successful_navigation_after_document_fetch(tmp_path):
    import asyncio
    from jit.live import LiveAnswer
    from jit.fake_runtime import FakeRuntime
    eps, records, source, _ = fixture()
    host=tmp_path/'example.com';host.mkdir();(host/'endpoints.json').write_text(json.dumps(eps))
    for fail in (False, True):
        opened=[]
        class Runner(LiveAnswer):
            async def execute(self, src, timeout):
                self.seq+=1
                if src.startswith('navigate('):
                    opened.append(src)
                    if fail:raise RuntimeError('navigation failed')
                    return None
                if 'js(' in src:
                    return dict(url='https://example.com/recipe/1',mime='text/html',base64=base64.b64encode(b'<main><p>Bread document content</p></main>').decode())
                ns=FakeRuntime(records).load(source);output=[];ns['done']=output.append;exec(src,ns)
                return json.loads(output[0])
            async def decision(self, questions, data, phase, timeout):
                if phase=='arguments':return {q['name']:{'choice':'KEEP'} for q in questions}
                if phase=='best':return {'best':{'choice':'c0'}}
                return {q['name']:{'probability':1.0} for q in questions}
        result=asyncio.run(Runner('Open the bread document','https://example.com','unused',tmp_path,'unused',session='borrowed',audit=tmp_path/str(fail)).run())
        assert opened and result['accepted'] is (not fail)
        if not fail:assert result['rows'][0]['opened_document']=='https://example.com/recipe/1'
