import json
from unittest.mock import patch
from jit.ingest import compile_host
from jit.generate import replay_reason
from test_compiler import record
from test_incremental import fake_label


def test_pending_reads_publish_before_label_and_retry_without_duplicate_ids(tmp_path, monkeypatch):
    monkeypatch.setenv('BDU_EXPLORE_INLINE', '1')
    def fail(endpoints, audit):
        published = json.loads((tmp_path/'endpoints.json').read_text())
        assert published[0]['labels_pending']
        assert published[0]['response_schema']
        assert replay_reason(published[0]) is None
        assert (tmp_path/'sdk.py').exists()
        raise RuntimeError('label unavailable')
    with patch('jit.ingest.label', side_effect=fail):
        try: compile_host([record()], tmp_path)
        except RuntimeError: pass
    with patch('jit.ingest.label', side_effect=fake_label):
        compile_host([record(), record()], tmp_path)
    endpoints = json.loads((tmp_path/'endpoints.json').read_text())
    assert len(endpoints) == len({e['id'] for e in endpoints}) == 1
    assert not endpoints[0].get('labels_pending')


def test_pending_writes_and_missing_schema_cannot_generate():
    for method, schema in [('POST', {'type':'object'}), ('GET', {})]:
        assert replay_reason(dict(method=method, response_schema=schema, labels_pending=True))


def test_task_end_cancels_crawl_while_compiler_is_blocked(tmp_path, monkeypatch):
    import asyncio
    import os
    import threading
    from jit.inline import run
    stop = tmp_path/'stop'
    entered = threading.Event()
    release = threading.Event()
    closed = asyncio.Event()
    async def crawl(origin, cdp, path, endpoints, goal, **options):
        assert options['loads'] == 12 and options['seconds'] == 40
        options['on_page']([record()])
        try:
            await asyncio.sleep(30)
        except asyncio.CancelledError:
            closed.set()
            return {'cancelled':True}
    def compile(recording, atlas, **kwargs):
        entered.set()
        release.wait(3)
    async def exercise():
        with patch('jit.inline.crawl', side_effect=crawl), patch('jit.inline.ingest', side_effect=compile):
            worker = asyncio.create_task(run('https://example.test', 'unused', tmp_path/'atlas', '', os.getpid(), str(stop)))
            try:
                assert await asyncio.to_thread(entered.wait, 2)
                stop.touch()
                await asyncio.wait_for(closed.wait(), 1)
                assert not worker.done()  # target closes independently of compilation
            finally:
                release.set()
                await asyncio.wait_for(worker, 3)
    asyncio.run(exercise())


def test_pending_public_function_survives_label_completion(tmp_path, monkeypatch):
    monkeypatch.setenv('BDU_EXPLORE_INLINE', '1')
    names = []
    def label(endpoints, audit):
        names.append(json.loads((tmp_path/'endpoints.json').read_text())[0]['function'])
        return fake_label(endpoints, audit)
    with patch('jit.ingest.label', side_effect=label):
        compile_host([record()], tmp_path)
    assert json.loads((tmp_path/'endpoints.json').read_text())[0]['function'] == names[0]


def test_incremental_schemas_do_not_wait_for_labels(tmp_path, monkeypatch):
    monkeypatch.setenv('BDU_EXPLORE_INLINE', '1')
    with patch('jit.ingest.label', side_effect=AssertionError('labels must be deferred')):
        compile_host([record('/one')], tmp_path, defer_labels=True)
        first = json.loads((tmp_path/'endpoints.json').read_text())
        compile_host([record('/one'), record('/two')], tmp_path, defer_labels=True)
    endpoints = json.loads((tmp_path/'endpoints.json').read_text())
    assert len(endpoints) == 2
    assert all(e['labels_pending'] and e['generated'] for e in endpoints)
    assert endpoints[0]['function'] == first[0]['function']
    with patch('jit.ingest.label', side_effect=fake_label):
        compile_host([record('/one'), record('/two')], tmp_path)
    final = json.loads((tmp_path/'endpoints.json').read_text())
    assert not any(e.get('labels_pending') for e in final)
    assert [e['function'] for e in final] == [e['function'] for e in endpoints]
