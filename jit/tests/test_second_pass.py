import unittest
from jit.ssr import lift_html
from jit.template import templates
from jit.generate import generate
from jit.fake_runtime import FakeRuntime,example_args
from test_compiler import record,labelled


class SecondPass(unittest.TestCase):
    def test_observed_provider_origin_allowed_unobserved_rejected(self):
        r=record();r['request']['url']='https://weather.example/api?q=x'
        es=labelled([r]);generate(es)
        self.assertTrue(es[0]['generated'])
        es[0]['origin']='https://unseen.example';generate(es)
        self.assertFalse(es[0]['generated'])
    def test_lift_main_content_and_resolve_links(self):
        html='<html><title>Fever</title><body><nav>Noise</nav><main><h1>Fever symptoms</h1><p>Chills</p><a href="/causes">Causes</a><script>secret</script><table><tr><th>Age</th><td>Adult</td></tr></table></main><footer>Footer</footer></body></html>'
        value=lift_html(html,'https://medical.example/search?q=fever')
        self.assertEqual(value['title'],'Fever')
        self.assertEqual(value['links'],[{'text':'Causes','href':'https://medical.example/causes'}])
        self.assertEqual(value['tables'],[[['Age','Adult']]])
        self.assertNotIn('secret',str(value));self.assertNotIn('Noise',str(value))
        r=record('/search?q=fever');r['request']['resource_type']='Document';r['response'].update(mime='text/html',body=html)
        es=labelled([r]);ns=FakeRuntime([r]).load(generate(es));page=ns[es[0]['function']](*example_args(es[0]))[0]
        self.assertIn('Chills',page.text_blocks)
        self.assertEqual(page.headings,['Fever symptoms'])
    def test_table_spans_preserve_column_meaning(self):
        page=lift_html('<main><table><tr><th>A</th><th>B</th></tr><tr><td colspan="2">23kg</td></tr></table></main>','https://example.com/')
        self.assertEqual(page['tables'][0],[['A','B'],['23kg','23kg']])
    def test_oversized_html_replays_recorded_lift(self):
        r=record('/detail/123');r['request']['resource_type']='Document'
        lifted=lift_html('<main><h1>Fever</h1><p>Chills</p></main>','https://example.com/detail/123')
        for format_name in ('webjit-main-v1', 'bdu-main-v1'):
            with self.subTest(format_name=format_name):
                r['response'].update(mime='text/html',body=None,body_truncated=True,body_lifted=lifted,body_lifted_format=format_name)
                es=labelled([r]);ns=FakeRuntime([r]).load(generate(es))
                self.assertIn('Chills',ns[es[0]['function']](*example_args(es[0]))[0].text_blocks)
    def test_label_evidence_prioritizes_actual_rows(self):
        from jit.label import plan
        e=templates([record(value={'search':{'searchDefinition':{'config':'x'*9000},'searchResults':{'provider':{'results':[{'name':'Dr Example'}]}}}})])[0]
        self.assertIn('Dr Example',plan(e)[2]['response_sample'])
    def test_single_entity_field_labels_use_raw_paths(self):
        r=record('/graphql',value={'data':{'product':{'name':'Book'}}},method='POST',body='{"query":"query { product { name } }"}')
        es=labelled([r]);es[0]['field_labels']=[{'path':['data','product','name'],'semantics':'title'}]
        ns=FakeRuntime([r]).load(generate(es))
        self.assertEqual(ns[es[0]['function']](*example_args(es[0]))[0].title,'Book')
    def test_cursor_uses_response_token(self):
        a=record('/api?cursor=&size=1',{'results':[{'name':'A'}],'nextCursor':'b'})
        b=record('/api?cursor=b&size=1',{'results':[{'name':'B'}],'nextCursor':None})
        es=labelled([a,b]);ns=FakeRuntime([a,b]).load(generate(es));e=es[0]
        self.assertEqual(e['pagination']['mode'],'cursor')
        e.pop('pagination_observations')
        regenerated=generate(es)
        self.assertEqual(e['pagination']['mode'],'cursor')
        self.assertIn(e['function']+'_pages',regenerated)
        self.assertEqual([x.title for x in ns[e['function']+'_pages'](*example_args(e))],['A','B'])
    def test_growing_size_deduplicates_prefix(self):
        a=record('/api?size=1',{'results':[{'name':'A'}]})
        b=record('/api?size=2',{'results':[{'name':'A'},{'name':'B'}]})
        es=labelled([a,b]);es[0]['params'][0]['semantics']='size'
        ns=FakeRuntime([a,b]).load(generate(es));e=es[0]
        self.assertEqual(e['pagination']['mode'],'growing_size')
        self.assertEqual([x.title for x in ns[e['function']+'_pages'](*example_args(e),max_pages=2)],['A','B'])
    def test_no_size_continuation_without_observation(self):
        es=labelled([record('/api?size=1')]);es[0]['params'][0]['semantics']='size';generate(es)
        self.assertIsNone(es[0]['pagination'])

if __name__=='__main__':unittest.main()
