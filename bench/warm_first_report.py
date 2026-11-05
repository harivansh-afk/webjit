"""Summarize frozen warm-first runs; never select or rerun individual tasks."""
from result_compat import loads as load_result_json
import collections
import json
import statistics
from pathlib import Path

ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/warm-first'

def read(path):return [load_result_json(l) for l in path.read_text().splitlines() if l.strip()]
def median(rows):return f'{statistics.median(r["wall_s"] for r in rows):.2f}' if rows else '—'
def passed(rows,key):return sum(r.get(key,{}).get('verdict') is True for r in rows)
def table(groups):
    lines=['| Arm | n | Judge A | Judge B | Median wall s | Mean calls | Mean tokens |',
           '|---|---:|---:|---:|---:|---:|---:|']
    for name,rows in groups:
        n=len(rows)
        lines.append(f'| {name} | {n} | {passed(rows,"judge_a")}/{n} | {passed(rows,"judge_b")}/{n} | {median(rows)} | {statistics.mean(r["model_calls"] for r in rows):.2f} | {statistics.mean(r["input_tokens"]+r["output_tokens"] for r in rows):,.0f} |' if rows else f'| {name} | 0 | — | — | — | — | — |')
    return '\n'.join(lines)

def main():
    groups={name:read(OUT/(name+'.judged.jsonl')) for name in ('answer','off','on')}
    for name,n in [('answer',38),('off',83),('on',83)]:
        assert len(groups[name])==n and len({r['task'] for r in groups[name]})==n
    assert {r['task'] for r in groups['off']}=={r['task'] for r in groups['on']}
    manifest=load_result_json((OUT/'answer-manifest.json').read_text())
    assert {r['binary_sha256'] for name in ('answer','on') for r in groups[name]}=={manifest['binary_sha256']}
    assert len({r['binary_sha256'] for r in groups['off']})==1
    assert all(r.get('webjit',{}).get('sdk_invoked',0)==0 for r in groups['off'])
    assert all(not r.get('warm_attempted') and not r.get('warm_accepted') and not r.get('warm_ms') for r in groups['off'])
    accepted=[r for r in groups['answer'] if r.get('p',0)>=.9]
    delivered=[r for r in groups['answer'] if r.get('accepted')]
    warm=[r for r in groups['on'] if r.get('warm_accepted')]
    warm_ids={r['task'] for r in warm}
    attempted_ids={r['task'] for r in groups['on'] if r.get('warm_attempted')}
    fallback=[r for r in groups['on'] if r.get('warm_attempted') and not r.get('warm_accepted')]
    before=read(ROOT/'bench/results/jit-answer.judged.jsonl')
    old=[r for r in before if r.get('p',0)>=.9]
    lines=['# Warm-first live measurement','',
           'One repeat per arm, as requested. Sonnet 5.5; unchanged bench/judge.py; build-3 browser isolated to port 19232. The full-split off/on arms retain one scratch profile and run serially, off then on; browser cache and task-order effects are not controlled. Final answerability is rerun on a fresh scratch profile after the SDK JSON-header correction. Registry replay is disabled in both full-split arms. The planner uses the default whole DSL prompt.', '',
           f'Live answerability coverage at p >= 0.90: **{len(old)}/38 ({len(old)/38:.1%}) before → {len(accepted)}/38 ({len(accepted)/38:.1%}) after**. Accepted Judge B: **{passed(old,"judge_b")}/{len(old)} before → {passed(accepted,"judge_b")}/{len(accepted)} after**. All-task median wall: {median(before)}s → {median(groups["answer"])}s; accepted-only median: {median(old)}s → {median(accepted)}s.', '',
           f'Completed accepted answers after fixes: {len(delivered)}/38, Judge B {passed(delivered,"judge_b")}/{len(delivered)}. Threshold-clearing runs without a completed answer: {len(accepted)-len(delivered)}; these remain in the threshold subset and count as incomplete in the offline judge.', '',
           table([('Warm-first off',groups['off']),('Warm-first on',groups['on'])]),'',
           table([('Warm accepted',warm),('Off, same tasks',[r for r in groups['off'] if r['task'] in warm_ids])]),'',
           table([('Off, no warm attempt',[r for r in groups['off'] if r['task'] not in attempted_ids]),('On, no warm attempt',[r for r in groups['on'] if r['task'] not in attempted_ids])]),'',
           'Calls and tokens in these tables are planner/phrasing usage; Decisions API requests and usage are separate below. Timeouts can prevent a child from returning usage, so these counters are lower bounds for interrupted requests. Warm attempts include the bounded candidate/decision/phrasing subprocess; accepted runs use one phrasing call and zero planner calls. The candidate subprocess is capped at 12 seconds; accepted rows receive one separate phrasing call capped at 30 seconds. warm_ms includes both phases, with warm_candidate_ms and warm_phrase_ms recorded separately.', '',
           f'Warm attempted: {sum(bool(r.get("warm_attempted")) for r in groups["on"])}/83; accepted: {len(warm)}/83. Flag-off rows all report false/false/zero for warm_attempted/warm_accepted/warm_ms.','',
           'The flag-off control uses the pre-header-correction binary. Subsequent runtime changes restore Content-Type: application/json for serialized SDK bodies and separate candidate/phrasing budgets inside the opt-in path; all 83 control traces show zero SDK invocations and zero warm attempts, so neither changed path was executed in the control. The corrected candidate is compared with both main and this control binary using the token-free local regression fixture (normalizing only DOM reference IDs). Each arm retains its binary hash.', '',
           '## Failures and limits','']
    for name,rows in groups.items():
        errors=collections.Counter(e.splitlines()[0] for r in rows for e in ([str(r['error'])] if r.get('error') else r.get('errors',[])))
        statuses=collections.Counter(r[k].get('status','unknown') for r in rows for k in ('judge_a','judge_b'))
        decisions=[d for r in rows for d in r.get('decisions',r.get('warm_decisions') or [])]
        events=collections.Counter(e.get('failure_class','success') if not e.get('success') else 'success' for r in rows for e in r.get('calls',r.get('webjit',{}).get('sdk_events',[])))
        lines += [f'- {name}: run errors {dict(errors)}; judge statuses {dict(statuses)}; SDK outcomes {dict(events)}; Decisions requests {len(decisions)}, usage '+json.dumps(dict(collections.Counter({k:sum(d.get('usage',{}).get(k,0) or 0 for d in decisions) for k in ('input_tokens','output_tokens')})))+'.']
    lines += ['', 'The answer arm has five tasks without eligible SDK candidates, one Weather Network redirect loop, and one AccuWeather phrasing max_tokens failure (p=0.87, below acceptance). ESPN and Allrecipes now complete and pass Judge B. Two remaining HTTP errors are StubHub 403s. The 36 fetch_or_origin events are generic fetch failures, versus 28 before; neither count identifies explicit origin-policy refusals, so this experiment does not show those errors were eliminated. Browser CORS and upstream restrictions remain in force.', '', 'Judge JSON parsing failed on one nonaccepted answer-arm row and two flag-off rows; they are counted as false, never dropped or retried. All accepted answer-arm and warm-first judgments completed.', '', 'All 18 installed atlases already contained observed_origins; their hashes remained fixed. No regeneration or relabeling was required. The runtime also supports endpoint origins and a top-level origins list.']
    warm_errors=collections.Counter(r.get('warm_error') for r in groups['on'] if r.get('warm_error'))
    lines += ['', f'Warm fallback: {len(fallback)} tasks; median attempted-phase overhead {statistics.median(r["warm_ms"] for r in fallback)/1000:.2f}s.' if fallback else 'No warm fallbacks.', 'Warm outcomes: '+json.dumps(dict(warm_errors)), '', 'The before comparison is historical, not interleaved. Single repeats do not establish statistical equivalence or a default-rollout win. Page CORS, HTTP errors, missing endpoint coverage, and task constraints still apply. Early preliminary answer runs were discarded for a redirect-test defect and a build/link overlap. The first complete answer run also exposed a JSON Content-Type compatibility issue; final coverage uses the full corrected rerun. A preliminary warm trial was also discarded when it exposed a combined candidate/phrasing deadline; the final warm trial uses separate budgets. No task was selectively retried.', '',
              '## Rollout and merge gate', '',
              'Keep warm-first off by default. Only three of 83 tasks accepted the fast path in this repeat. They all passed Judge B and used one phrasing call, but rejected attempts add latency. The aggregate on/off improvement also appears on tasks that never attempted warm-first; this serial single-repeat experiment cannot attribute the whole gain to the feature.', '',
              'Tests and the default-off setting pass. Token-free fixtures produce identical planner requests and answers against main and the measured control with the flag unset or zero, normalizing only DOM reference IDs. Live flag-off non-regression is not established: its Judge B is 37/83 and median wall is 37.17s versus historical main repeats at 40/83 and 26.36s, then 42/83 and 30.06s. These controls are not contemporaneous, so this neither proves a code regression nor satisfies an empirical no-regression gate. Leave the PR unmerged under the requested condition.', '',
              '## Reproduction', '', '```sh',
              'sh bench/results/warm-first/launch.sh > /tmp/webjit-warm-first/browser.log 2>&1',
              'uv run --no-project python bench/warm_first_measure.py --phase off',
              'uv run --no-project python bench/warm_first_measure.py --phase on',
              '# Restart the owned scratch browser with a fresh profile before answerability.',
              'uv run --no-project python bench/warm_first_measure.py --phase answer',
              'uv run --no-project python bench/warm_first_report.py',
              'cargo test --workspace --lib',
              'export WEBJIT_TEST_CHROME=/nix/store/xbxz077kh6zk5hkxi0qalnba3b2bv8zv-chromium-149.0.7827.114/bin/chromium',
              'cargo test -p webjit --bin webjit',
              'uv run --project jit python -m unittest discover -s jit/tests -q',
              "uv run --no-project --with anthropic --with selectolax python -m unittest discover -s bench -p 'test_harness.py'",'node --test crates/program/tests/sdk_fetch.test.cjs',
              'WEBJIT_BASELINE_BIN=/home/rathi/Documents/Git/webjit/target/release/webjit WEBJIT_CANDIDATE_BIN=$PWD/target/release/webjit uv run --no-project python bench/test_warm_off.py',
              'WEBJIT_BASELINE_BIN=/tmp/webjit-warm-first/control-webjit WEBJIT_CANDIDATE_BIN=$PWD/target/release/webjit uv run --no-project python bench/test_warm_off.py',
              'git diff --check','```','',
              'Validation: 88 workspace library tests, 22 CLI tests (one pre-existing explicit-navigation fixture ignored), 40 JIT tests, 34 harness tests, three JavaScript tests, and both local flag-off equivalence fixtures passed. The CLI suite includes the owned headless browser fixture for allowed redirects, no network transmission to denied redirects, newly observed page origins, and SDK JSON POST compatibility. Release build passed.', '',
              'The measurement driver records the exact answer and full-split harness commands, supplies the OpenAI key from the requested file without printing it, and runs the unchanged judge stream after each row. answer-manifest.json freezes atlas and answer binary hashes; full-split rows retain binary hashes and prompt provenance.']
    (OUT/'report.md').write_text('\n'.join(lines)+'\n')
    print('\n'.join(lines[:11]))

if __name__=='__main__':main()
