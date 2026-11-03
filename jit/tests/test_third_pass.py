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

    def test_linked_sequence(self):
        from jit.answerability import linked_sequences
        es=[dict(id='s',semantics='search'),dict(id='d',semantics='detail',origin='https://example.com',template='/recipe/{id}',params=[dict(name='id',location='path')])]
        cs=[dict(endpoint='s',function='search_recipes',args=['bread'],replayed=True,rows=[{'links':[{'href':'https://example.com/recipe/1'}]}]),dict(endpoint='d',function='detail_recipe',args=[1],replayed=True,rows=[{'rating':4.8}])]
        pairs=linked_sequences(cs,es)
        self.assertEqual(len(pairs),1)
        self.assertEqual(pairs[0]['args'],[['bread'],[1]])
        cs[0]['rows']=[]
        self.assertEqual(linked_sequences(cs,es),[])

    def test_generator_brief_collision_and_dictionary_variant(self):
        import copy,ast
        from jit.generate import generate
        e=dict(id='e_one',origin='https://example.com',page_origin='https://example.com',template='/recipe/{path_2}',method='GET',params=[dict(name='path_2',location='path',type='int',example=1,semantics='id')],body=None,graphql=None,data=True,semantics='detail',response_samples=[{'name':'Bread'}],response_schema={'type':'object','properties':{'name':{'type':'string'}}},field_labels=[dict(path=['name'],semantics='title')])
        second=copy.deepcopy(e);second['id']='e_two'
        es=[e,second];source=generate(es)
        self.assertEqual(es[0]['function'],'detail_recipe')
        self.assertEqual(es[1]['function'],'detail_recipe_2')
        self.assertIn('recipe_id: int',es[0]['signature'])
        tree=ast.parse(source)
        fn=next(n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='detail_recipe')
        self.assertIn('Bread',ast.get_docstring(fn));self.assertIn('title',ast.get_docstring(fn))
        monty=ast.parse(generate(copy.deepcopy(es),'monty'))
        self.assertEqual([n.name for n in ast.walk(monty) if isinstance(n,ast.ClassDef)], ['Site'])
        self.assertFalse(any(isinstance(n,(ast.Yield,ast.YieldFrom)) for n in ast.walk(monty)))
