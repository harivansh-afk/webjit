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
