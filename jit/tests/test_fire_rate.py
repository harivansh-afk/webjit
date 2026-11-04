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
