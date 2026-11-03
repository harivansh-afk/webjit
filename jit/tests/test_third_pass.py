import unittest
from jit.naming import noun,parameter,documentation
from jit.answerability import candidates,noun_choices

class ThirdPass(unittest.TestCase):
    def test_resource_and_parameters(self):
        e={'template':'/recipe/{path_2}/banana-bread/','params':[]}
        self.assertEqual(noun(e),'recipe')
        self.assertEqual(parameter({'name':'path_2','semantics':'id'},'recipe'),'recipe_id')
        self.assertEqual(parameter({'name':'query','semantics':'query'},'recipe'),'q')
    def test_doc_fields_actions_bounded(self):
        e=dict(semantics='detail',noun='recipe',method='GET',template='/recipe/{id}',params=[],row_fields=[dict(name='title',type='str',path=['name'])],actions=[{'kind':'click'}])
        doc=documentation(e,'RecipeRow',[{'name':'a'*1000}])
        self.assertIn('detail recipe',doc.lower());self.assertIn('click',doc);self.assertLess(len(doc),550)
    def test_candidates_observed_and_goal(self):
        e=dict(id='e',function='search_recipes',generated=True,semantics='search',origin='https://example.com',template='/search?q={q}',method='GET',body=None,params=[dict(name='q',python_name='q',location='query',type='str',example='bread',semantics='query')])
        r=dict(request=dict(url='https://example.com/search?q=cake',method='GET'),response=dict(status=200),action=None)
        cs=candidates([e],[r],'banana bread')
        self.assertEqual({tuple(c['args']) for c in cs},{('cake',),('banana bread',)})
        self.assertIn('banana bread',noun_choices('Search for banana bread'))
