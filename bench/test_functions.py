"""Adoption accounting must come from issued calls and delivered look hints."""
import unittest
from measure import function_metrics

class FunctionMetrics(unittest.TestCase):
    def test_counts_only_tools_and_look_hints(self):
        messages = [
            {"type":"assistant","message":{"content":[
                {"type":"text","text":"site.fake(); done('x', save='fake'); functions: fake() -> rows"},
                {"type":"tool_use","id":"l","name":"mcp__webjit__look","input":{}},
                {"type":"tool_use","id":"d","name":"mcp__webjit__do","input":{"program":"# site.fake()\nrows = site.search(q='x')\ndone(rows, save='search_rows')"}},
                {"type":"tool_use","id":"r","name":"mcp__webjit__run","input":{"name":"search_rows"}}]}},
            {"type":"user","message":{"content":[
                {"type":"tool_result","tool_use_id":"l","content":[{"type":"text","text":"url: https://test/\ntitle: test\nfunctions: top() -> str, search(q:str) -> rows{title,url}\n  sample: {\"title\":\"fake()\"}"}]},
                {"type":"tool_result","tool_use_id":"d","content":"functions: fake() -> str"}]}}
        ]
        self.assertEqual(function_metrics(messages), dict(functions_offered=2, functions_called=2, save_used=1))

    def test_empty_and_broken_program(self):
        self.assertEqual(function_metrics([]), dict(functions_offered=0, functions_called=0, save_used=0))
        self.assertEqual(function_metrics([{"type":"assistant","message":{"content":[{"type":"tool_use","id":"d","name":"mcp__webjit__do","input":{"program":"bad("}}]}}])["functions_called"], 0)

class WarmRetention(unittest.TestCase):
    def test_warm_uses_retained_data_and_frozen_cold_binary(self):
        import contextlib
        import io
        import json
        from pathlib import Path
        import tempfile
        from unittest.mock import patch
        import reliability as r
        (r.ROOT / '.local').mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=r.ROOT / '.local') as temp:
            root=Path(temp); (root/'bench').mkdir()
            task=dict(id='site',goal='read',expect=['ok'],backfill=False)
            (root/'bench/reliability-tasks.json').write_text(json.dumps([task]))
            release=root/'release'; release.write_bytes(b'cold executable')
            args=r.argparse.Namespace(command='run',arms='webjit',repeats=2,model='sonnet',parallel=1,
                label='cold',dry_run=False,tasks='all',phase='cold',keep_data=True,warm_from=None)
            phases=[]
            def fake(task,n,arm,phase,state,artifacts,manifest):
                data=state/task['id']/str(n)/arm/'data'; data.mkdir(parents=True,exist_ok=True)
                marker=data/'learned.json'
                if phase=='warm': self.assertEqual(marker.read_text(),'learned')
                else: marker.write_text('learned')
                self.assertEqual(Path(manifest['webjit_binary']).read_bytes(),b'cold executable')
                raw=artifacts/f'{n}-{phase}.json'; raw.write_text('[]')
                phases.append(phase)
                return dict(task=task['id'],repeat=n,arm=arm,phase=phase,stdout=str(raw.relative_to(root)),
                    wall_seconds=1,error=None,**{'pass':True},**{field:10 for field in r.TOKEN_FIELDS})
            with patch.object(r,'ROOT',root), patch.object(r.measure,'WEBJIT',release), \
                patch.object(r.measure,'command',return_value='version'), \
                patch.object(r.measure,'arm_guidance',return_value='same guidance'), \
                patch.object(r.shutil,'which',return_value='/stock/chromium'), \
                patch.object(r.measure,'run_one',side_effect=fake), contextlib.redirect_stdout(io.StringIO()):
                self.assertTrue(r.run(args))
                release.write_bytes(b'new build must not replace the cold executable')
                args.phase='warm'; args.label='warm'; args.warm_from='cold'
                self.assertTrue(r.run(args))
            self.assertEqual(phases,['cold','cold','warm','warm'])
