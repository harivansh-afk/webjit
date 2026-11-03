import ast
import json
import unittest
from copy import deepcopy
from jit.template import templates, gql_safe
from jit.generate import generate
from jit.fake_runtime import FakeRuntime, example_args


def record(path='/api/items/123?q=book&page=1', value=None, method='GET', body=None):
    if value is None: value = {'results':[{'name':'Book','cost':12.5,'meta':{'sku':'a'}}]}
    return dict(origin='https://example.com',action={'kind':'search'},
                request=dict(url='https://example.com'+path,method=method,post_data=body,headers={}),
                response=dict(status=200,mime='application/json',body=json.dumps(value),body_truncated=False))


def labelled(records):
    es=templates(records)
    for e in es:
        e.update(data=True,safe=True,safe_probability=.99,semantics='search',
                 field_labels=[{'path':['results','*','name'],'semantics':'title'},
                               {'path':['results','*','cost'],'semantics':'price'}])
        for p in e['params']:
            p['semantics'] = 'page' if p['name']=='page' else 'query'
    return es


class TemplateTests(unittest.TestCase):
    def test_ids_query_and_schema_union(self):
        es = templates([record(),record('/api/items/456?page=2&q=pen',{'results':[{'name':'Pen','cost':None}]})])
        self.assertEqual(len(es),1)
        e=es[0]
        self.assertEqual(e['template'],'/api/items/{path_3}?page={page}&q={q}')
        self.assertEqual(e['params'][0]['type'],'int')
        self.assertEqual(set(e['response_schema']['properties']['results']['items']['properties']['cost']['type']),{'null','number'})
    def test_uuid_hex_varying_and_query_keys(self):
        for ids in [('550e8400-e29b-41d4-a716-446655440000','550e8400-e29b-41d4-a716-446655440001'),('deadbeef','abcdefaa'),('blue-book','red-book')]:
            es=templates([record('/api/items/'+x) for x in ids])
            self.assertEqual(len(es),1)
            self.assertIn('{path_3}',es[0]['template'])
        self.assertEqual(len(templates([record('/api?q=x'),record('/api?sort=x')])),2)
    def test_varying_middle_segment(self):
        es=templates([record('/api/books/blue/details'),record('/api/books/red/details')])
        self.assertEqual(len(es),1)
        self.assertEqual(es[0]['template'],'/api/books/{path_3}/details')
    def test_graphql_operations(self):
        rows=[record('/graphql',method='POST',body=json.dumps({'operationName':op,'query':'query '+op+'($q:String){items(q:$q){id}}','variables':{'q':'book'}})) for op in ['Search','Detail']]
        self.assertEqual(len(templates(rows)),2)
        self.assertTrue(gql_safe({'query':'query { items { id } }'}))
        self.assertFalse(gql_safe({'query':'mutation { deleteItem(id:1) }'}))
        self.assertFalse(gql_safe({'operationName':'Search','extensions':{}}))
    def test_mime_variants_do_not_duplicate_ids(self):
        a,b=record(),record()
        b['response'].update(mime='text/html',body='unavailable',status=503)
        es=templates([a,b])
        self.assertEqual(len(es),1)
        self.assertEqual(es[0]['observations'],2)
    def test_no_body_not_schema(self):
        r=record();r['response']['body_truncated']=True
        self.assertEqual(templates([r])[0]['response_samples'],[])


class GeneratorTests(unittest.TestCase):
    def test_typed_rows_replay_and_page_helper(self):
        rows=[record()]
        es=labelled(rows);source=generate(es)
        self.assertFalse(any(isinstance(x,(ast.Import,ast.ImportFrom)) for x in ast.walk(ast.parse(source))))
        ns=FakeRuntime(rows).load(source);e=es[0]
        answer=ns[e['function']](*example_args(e))
        self.assertEqual(answer[0].title,'Book')
        self.assertEqual(answer[0].price,12.5)
        self.assertEqual(answer[0].meta_sku,'a')
        self.assertIn(e['function']+'_pages',ns)
    def test_examples_prefer_replayable_observation(self):
        a=record('/api/items/1');a['response'].update(status=204,body=None,body_truncated=True)
        b=record('/api/items/2')
        es=labelled([a,b]);ns=FakeRuntime([a,b]).load(generate(es))
        self.assertTrue(ns[es[0]['function']](*example_args(es[0])))
    def test_content_rows_not_filter_metadata(self):
        r=record(value={'fq':['type:campground'],'results':[{'name':'Alpine Ridge','cost':12.5}]})
        es=labelled([r]);ns=FakeRuntime([r]).load(generate(es))
        self.assertEqual(ns[es[0]['function']](*example_args(es[0]))[0].title,'Alpine Ridge')
    def test_null_and_builtin_field_names(self):
        r=record(value={'results':[{'str':None,'name':'Book','__typename':'Product'}]})
        es=labelled([r]);ns=FakeRuntime([r]).load(generate(es))
        self.assertIsNone(ns[es[0]['function']](*example_args(es[0]))[0].str)
    def test_schema_deopt(self):
        es=labelled([record()]);source=generate(es)
        ns=FakeRuntime([record(value={'results':[{'cost':'oops'}]})]).load(source)
        with self.assertRaisesRegex(ValueError,'missing|expected'):
            ns[es[0]['function']](*example_args(es[0]))
    def test_unsafe_and_cross_origin(self):
        for method in ['DELETE','PUT','PATCH','POST']:
            es=labelled([record(method=method)]);es[0]['safe_probability']=.9
            generate(es);self.assertFalse(es[0]['generated'])
        es=labelled([record()]);es[0]['origin']='https://evil.example'
        generate(es);self.assertFalse(es[0]['generated'])
    def test_mutation_rejected_even_labelled_safe(self):
        es=labelled([record('/graphql',method='POST',body='{"query":"mutation { erase }"}')])
        generate(es);self.assertFalse(es[0]['generated'])
    def test_encoding_and_exact_replay(self):
        r=record('/api?q=a%26b%20%C3%A9');es=labelled([r]);ns=FakeRuntime([r]).load(generate(es))
        self.assertTrue(ns[es[0]['function']](*example_args(es[0])))
        with self.assertRaisesRegex(ValueError,'Replay miss'):
            ns[es[0]['function']]('unseen')
    def test_graphql_error_payload_is_not_a_data_row(self):
        r=record('/graphql',value={'errors':[{'message':'backend failed'}]},method='POST',body='{"query":"query { items }"}')
        es=labelled([r]);generate(es)
        self.assertFalse(es[0]['generated'])
    def test_graphql_body_variables(self):
        body=json.dumps({'operationName':'Search','query':'query Search($q:String){items(q:$q){id}}','variables':{'q':'123'}})
        r=record('/graphql',method='POST',body=body)
        es=labelled([r]);ns=FakeRuntime([r]).load(generate(es))
        self.assertTrue(ns[es[0]['function']](*example_args(es[0])))
    def test_identifier_collision(self):
        es=labelled([record('/api?class=x&a-b=z&a_b=y')]);ns=FakeRuntime([record('/api?class=x&a-b=z&a_b=y')]).load(generate(es))
        self.assertTrue(ns[es[0]['function']](*example_args(es[0])))

if __name__=='__main__': unittest.main()
