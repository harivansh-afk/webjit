"""Reproduce pass-two aggregates, routing audit, and the per-task/repeat matrix."""
from result_compat import loads as load_result_json
import collections
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / 'bench/results'
MARKER = '\n## Pass two: SDK plus independent verification\n'


def load(name):
    # Page text may contain Unicode line separators inside JSON strings.
    with (RESULTS/name).open() as stream:
        return [load_result_json(line) for line in stream if line.strip()]


def table(groups):
    out = ['| Arm | Runs | Judge A | Judge B | Median wall s | Mean calls (all models) | Mean tokens (all models) | SDK runs / calls | Routes selected / followed | Zero-navigation returns |',
           '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    for name, data in groups:
        n = len(data)
        a, b = [sum(r[j]['verdict'] is True for r in data) for j in ('judge_a','judge_b')]
        jit = all(r.get('experiment_pass') == 2 for r in data)
        sdk = f"{sum(r.get('sdk_calls',0)>0 for r in data)}/{n} / {sum(r.get('sdk_calls',0) for r in data)}" if jit else 'not recorded'
        routes = f"{sum(bool(r.get('routing',{}).get('selected')) for r in data)} / {sum(bool(r.get('routing_hit')) for r in data)}" if jit else 'not recorded'
        zero = sum(bool(r['completed'] and r.get('navigations_after_first')==0) for r in data)
        z = f'{zero}/{n} ({zero/n:.1%})' if jit else 'not recorded'
        out.append(f'| {name} | {n} | {a}/{n} ({a/n:.1%}) | {b}/{n} ({b/n:.1%}) | {statistics.median(r["wall_s"] for r in data):.2f} | {statistics.mean(r["model_calls"] for r in data):.2f} | {statistics.mean(r["input_tokens"]+r["output_tokens"] for r in data):,.0f} | {sdk} | {routes} | {z} |')
    return '\n'.join(out)


def examples(warm):
    def sdk_returned(r):
        return any(o.get('function','').startswith('site.') and 'value' in o for t in r.get('trace',[]) for o in t.get('host_results',[]))
    one = [r for r in warm if r['judge_b']['verdict'] and r.get('planner_calls')==1 and sdk_returned(r)]
    def rejected_answer(v):
        return not v['accepted'] and any(name != 'loading' and a['probability'] < .5 for name,a in v.get('answers',{}).items())
    repaired = [r for r in warm if r['judge_b']['verdict'] and any(rejected_answer(v) for v in r.get('verifications',[]))]
    failures = [r for r in warm if not r['judge_b']['verdict'] and r.get('trace')]
    out = []
    for label, candidates, mode in [('SDK one-planner-call pass',one,'last'),('Verifier rejection repaired on re-entry',repaired,'repair'),('Failure',failures,'last')]:
        out.append('### '+label+'\n')
        if not candidates:
            out.append('No run met this category.\n')
            if label.startswith('SDK'):
                candidates = [r for r in warm if r['judge_b']['verdict'] and sdk_returned(r)]
                if candidates:
                    out.append('For diagnosis only, the following is an SDK-returning program from a multi-call pass. It did **not** finish the task in one call; later programs were needed.\n')
                    mode = 'sdk_read'
            if not candidates:
                continue
        row = min(candidates,key=lambda r:(r.get('navigations_after_first',0)>0 if mode=='last' and label.startswith('SDK') else False, sum(len(t['program']) for t in r['trace'])))
        out.append(f"Task `{row['task']}`, repeat {row['repeat']}: {row['task_definition']['goal']}\n\nJudge A/B: {row['judge_a']['verdict']}/{row['judge_b']['verdict']}; planner calls {row.get('planner_calls')}, total calls {row['model_calls']}, SDK calls {row['sdk_calls']}.\n")
        selected = [row['trace'][-1]]
        if mode == 'sdk_read':
            selected = [next(t for t in row['trace'] if any(o.get('function','').startswith('site.') and 'value' in o for o in t.get('host_results',[])))]
        if mode == 'repair':
            first = next(t for t in row['trace'] if t.get('verification') and rejected_answer(t['verification']))
            out.append('Rejected candidate: '+json.dumps(first['verification'],ensure_ascii=False)[:1800]+'\n')
            selected = [first,row['trace'][-1]]
        if not row['judge_b']['verdict']:
            out.append('Failure: '+row['judge_b']['failure_reason']+'\n')
        for trace in selected:
            out.append('```python\n'+trace['program'].strip()+'\n```\n')
    return '\n'.join(out)


def main():
    ui = load('jit-pass2-ui.judged.jsonl')
    warm = load('jit-pass2-warm.judged.jsonl')
    answerable = set(load_result_json((RESULTS/'jit-pass2-answerable.json').read_text()))
    tasks = load_result_json((RESULTS/'jit-warm-tasks.json').read_text())
    assert len(ui)==len(warm)==64 and len(answerable)==8
    keys = {(t['id'],rep) for t in tasks for rep in (1,2)}
    assert {(r['task'],r['repeat']) for r in warm} == keys
    assert {(r['task'],r['repeat']) for r in ui} == keys
    for row in warm:
        control = next(r for r in ui if (r['task'],r['repeat'])==(row['task'],row['repeat']))
        assert row['task_sha256']==control['task_sha256']
    full = table([('ui historical',ui),('jit-warm + verifier',warm)])
    subset = table([('ui historical, answerable', [r for r in ui if r['task'] in answerable]),('jit-warm + verifier, answerable',[r for r in warm if r['task'] in answerable])])
    print(full+'\n\n'+subset)
    section = MARKER + '\nTwo warm repeats on the fixed 32 tasks / 12 atlas hosts, compared with both historical UI repeats. The answerable subset is the **eight exact task goals** marked yes in `jit/report.md`, not every task on those sites.\n\n### All 32 tasks (64 runs per arm)\n\n'+full+'\n\n### Eight compiler-answerable tasks (16 runs per arm)\n\n'+subset+'\n'
    b_delta = (sum(r['judge_b']['verdict'] for r in warm)-sum(r['judge_b']['verdict'] for r in ui))/64*100
    wall_ratio = statistics.median(r['wall_s'] for r in warm)/statistics.median(r['wall_s'] for r in ui)
    section+=f"\nAgainst historical UI, warm changes Judge B by {b_delta:+.1f} percentage points and median wall time is {wall_ratio:.2f}× UI. This is experimental harness evidence, not approval to enable SDKs in the default brief; the protocol’s three-repeat rollout gate is not evaluated here.\n"
    section+='\nCalls and tokens include Sonnet planning **and** Decisions routing/verifying, including transport retries. Judge costs are separate. Historical UI SDK/routing/navigation counters were not recorded and are not assumed zero. A routing hit means the selected >0.6-probability function was actually invoked, even if the call failed. Zero-navigation returns require local proof checks and independent acceptance, but may still fail Judge B.\n'
    section+=f"\nWarm planner calls: {sum(r.get('planner_calls',0) for r in warm)}; Decisions calls: {sum(r.get('decision_calls',0) for r in warm)}; Decisions input/output tokens: {sum(r.get('decision_input_tokens',0) for r in warm):,}/{sum(r.get('decision_output_tokens',0) for r in warm):,}. Zero-navigation AND Judge B passes: {sum(r['completed'] and r['navigations_after_first']==0 and r['judge_b']['verdict'] for r in warm)}/64.\n"
    accepted = [r for r in warm if r['completed']]
    section+=f"\nVerifier-accepted returns: {len(accepted)}/64; accepted returns failing Judge B: {sum(not r['judge_b']['verdict'] for r in accepted)}/{len(accepted)}. Median recorded browser/host time: UI {statistics.median(r['env_ms'] for r in ui)/1000:.2f}s; warm {statistics.median(r['env_ms'] for r in warm)/1000:.2f}s (host wrappers may include nested SDK/fetch work).\n"
    section+='\nMeasured runtime source: `8c29da1`; the batch started at `03505e0`. Later measured-row commit labels reflect report-only commits, not runtime changes. Recorded binary SHA-256 values: '+', '.join('`'+h+'`' for h in sorted({r['binary_sha256'] for r in warm if r.get('binary_sha256')}))+'.\n'
    repaired = sum(r['judge_b']['verdict'] and any(not v['accepted'] and any(n!='loading' and a['probability']<.5 for n,a in v.get('answers',{}).items()) for v in r.get('verifications',[])) for r in warm)
    section+=f'\nVerifier-rejected requirement/answer candidates subsequently repaired into Judge B passes: {repaired}/64 runs.\n'
    section+='\n### Routing choices\n\n| Site | Routing outcome | Runs | Followed |\n|---|---|---:|---:|\n'
    routes=collections.defaultdict(list)
    for row in warm:
        routing=row.get('routing',{})
        choice = routing.get('answer',{}).get('choice', 'no atlas')
        outcome = routing.get('selected') or ('unavailable' if routing.get('error') else (choice + ' (not above 0.6)' if choice not in ('none', 'no atlas') else choice))
        routes[(routing.get('host', 'setup failed'),outcome)].append(row)
    for (host,fn),data in sorted(routes.items()):
        section+=f'| {host} | `{fn}` | {len(data)} | {sum(bool(r.get("routing_hit")) for r in data)} |\n'
    section+='\n### Per-task matrix\n\nEach A/B pair is Judge A then Judge B (1=pass, 0=fail), shown for repeat 1 and repeat 2. `*` marks a compiler-answerable task. Full IDs, goals, and row counters are retained in `bench/results/jit-pass2-matrix.json`.\n\n| Task | UI A/B r1; r2 | Warm A/B r1; r2 | Warm wall s r1/r2 | SDK calls r1/r2 | Route hit r1/r2 | Verified zero-nav r1/r2 | Verifier rejects r1/r2 |\n|---|---|---|---:|---:|---|---|---:|\n'
    matrix=[]
    def verdict(r):return f"{int(r['judge_a']['verdict'])}/{int(r['judge_b']['verdict'])}"
    for task in tasks:
        a=[next(r for r in ui if r['task']==task['id'] and r['repeat']==rep) for rep in (1,2)]
        b=[next(r for r in warm if r['task']==task['id'] and r['repeat']==rep) for rep in (1,2)]
        short=task['goal'].split(' and ',1)[-1].replace('|','/')
        label=task['id'][:8]+('*' if task['id'] in answerable else '')+' '+short
        section+='| '+label+' | '+'; '.join(map(verdict,a))+' | '+'; '.join(map(verdict,b))+' | '
        section+=' / '.join(f"{r['wall_s']:.2f}" for r in b)+' | '+' / '.join(str(r.get('sdk_calls',0)) for r in b)+' | '
        section+=' / '.join(str(int(r.get('routing_hit',False))) for r in b)+' | '+' / '.join(str(int(r['completed'] and r['navigations_after_first']==0)) for r in b)+' | '+' / '.join(str(sum(not v['accepted'] for v in r.get('verifications',[]))) for r in b)+' |\n'
        fields=('repeat','completed','wall_s','model_calls','planner_calls','input_tokens','output_tokens','sdk_calls','routing','routing_hit','navigations_after_first','judge_a','judge_b','error')
        matrix.append({'task':task,'answerable':task['id'] in answerable,'ui':[{k:r.get(k) for k in fields} for r in a],'warm':[{k:r.get(k) for k in fields} for r in b]})
    (RESULTS/'jit-pass2-matrix.json').write_text(json.dumps(matrix,indent=2)+'\n')
    section+='\n### Verification and failure audit\n\n'
    for label, count in [('Independent rejections',sum(not v['accepted'] for r in warm for v in r.get('verifications',[]))),('Read-to-brief fallbacks',sum(r.get('read_fallbacks',0) for r in warm)),('Terminal execution failures',sum(bool(r.get('error')) for r in warm)),('Rows flagged ineligible (not all site blocks)',sum(bool(r.get('ineligible')) for r in warm))]:
        section+=f'- {label}: {count}.\n'
    errors=collections.Counter(t['error'].strip().splitlines()[-1][:180] for r in warm for t in r.get('trace',[]) if t.get('error'))
    section+=f"\nSuccessful SDK returns (not just attempts): {sum(any(o.get('function','').startswith('site.') and 'value' in o for t in r.get('trace',[]) for o in t.get('host_results',[])) for r in warm)}/64 runs.\n"
    section+='\nMost frequent program/re-entry failures (full traces retained):\n\n'+ '\n'.join(f'- {n}: `{error}`' for error,n in errors.most_common(20))+'\n'
    section+='\n### Method and limitations\n\nThe program pre-imports re/json/math and declares stable requirements before any host call. Empty, unrecorded, or stale proof citations fail locally. The independent verifier receives the goal, requirements, actual host reads (including typed SDK results), passed guards, final brief, and final answer; only already-grounded proof excerpts are added to its read context. It never receives the planner\'s unsupported proof claims as observed facts. Request shape and name/probability validation follow `crates/verify/src/lib.rs`. Requirement/support probabilities below 0.5 reject; the positive loading predicate is inverted, so loading probability above 0.5 rejects. Transport/schema failures fail closed after one retry. At most three planner re-entries remain.\n\nThe router makes one choice for each task/site before planning, with SDK signatures/docstrings as evidence. A choice above 0.6 is prioritized as site.<fn>. `require` declarations and verifier acceptance do not replace the existing independent benchmark judges. Navigation is limited to the task root or URLs observed in briefs/reads; direct JS navigation/actions are rejected. Existing same-origin replay restrictions remain, so the compiler\'s external-origin answerability claims are not all executable by this arm. The UM-Dearborn, Weather Network, Thumbtack and Healthgrades proof sequences need external-origin access; this measures the restricted arm, not full compatibility with the compiler\'s revised observed-origin policy.\n\nAtlas SDKs and the policy fields consumed by the runtime were frozen from the user atlas before either repeat. Pass two reused the private browser profile from pass one without per-task cookie/cache resets. Historical UI is not a simultaneous control; browser/site state and other host jobs remain confounders. Two repeats satisfy the requested measurement, not the three-repeat default rollout gate.\n'
    empty_routes = [r for r in warm if any(d['phase']=='routing' and len(d['request']['questions'][0]['choices'])==1 for d in r.get('decisions',[]))]
    section+=f'\nEmpty SDK catalogs caused {sum(len(d["attempts"]) for r in empty_routes for d in r.get("decisions",[]) if d["phase"]=="routing")} failed routing attempts across {len(empty_routes)} measured runs. The [Decisions choice schema](https://developers.openai.com/api/reference/resources/decisions/methods/create) requires at least two unique choices. A post-measurement fix resolves an empty catalog deterministically to `none` without a request; these measured rows and costs remain unchanged.\n'
    section+='\n### Actual program examples\n\n'+examples(warm)
    section+='\n### Commands\n\nThe browser was started with `sh /tmp/webjit-jit-experiment/launch.sh > /tmp/webjit-jit-experiment/browser-pass2.log 2>&1`; the script uses the build-3 Chromium binary, private profile `/tmp/webjit-jit-experiment/profile`, port 19227 and the Wayland flags recorded in pass one.\n\n```sh\nexport OPENAI_API_KEY=$(cat /home/rathi/Documents/Git/computer-use/.openai-api-key)\nexport WEBJIT_CDP=http://127.0.0.1:19227 WEBJIT_SESSION=jit-experiment\nexport ANTHROPIC_MODEL=claude-sonnet-5-5\nexport JIT_ATLAS=bench/results/jit-pass2-atlas\nuv run --no-project python bench/jit_pass2_setup.py\nuv run --no-project --with selectolax python -m unittest discover -s bench -p \'test_*.py\'\nuv run --no-project python bench/jit_decisions_smoke.py\nJIT_WEBJIT=/home/rathi/Documents/Git/webjit/target/release/webjit uv run bench/jit_smoke.py\nuv run bench/harness.py --arms jit-warm --repeats 2 --tasks-file bench/results/jit-warm-tasks.json --webjit /home/rathi/Documents/Git/webjit/target/release/webjit --results bench/results/jit-pass2-warm.jsonl\nuv run bench/jit_judge_stream.py bench/results/jit-pass2-warm.jsonl --expected 64\nuv run --no-project python bench/jit_pass2_report.py\ngit diff --check\n```\n'
    section+='\nFinal validation after merging current main into the experiment branch: 63 unit tests passed; live CDP host smoke passed; live Decisions routing and wrong-answer rejection smoke passed; `git diff --check` passed. The private Chromium was stopped and `ss` confirmed no listener on TCP port 19227. All 64 measured rows and judgments are preserved unchanged.\n'
    doc=ROOT/'docs/evidence/jit-experiment.md'
    original=doc.read_text().split(MARKER)[0]
    doc.write_text(original+'\n'+'\n'.join(line.rstrip() for line in section.splitlines())+'\n')

if __name__ == '__main__':
    main()
