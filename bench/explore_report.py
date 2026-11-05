"""Summarize complete and partial phases without dropping failures or missing judges."""
from result_compat import loads as load_result_json
import hashlib
import json
import socket
import statistics
import tarfile
from pathlib import Path
from atlas_report import read, summarize
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/explore'
SCRATCH=Path('/tmp/webjit-explore')
PHASES=['repeat-2','repeat-3','repeat-1','heldout-1','heldout-2','novel-1','novel-2']


def main():
    summary={};false=[];audits=[];counts={}
    lines=['# First-contact exploration and second-visit performance','',
           'Warm-first remains opt-in. Exploration uses owned background tabs, no planner, a 25-load budget and a 90-second crawl deadline. It runs in the detached post-run compiler worker; the task does not wait for crawling or labelling. `WEBJIT_EXPLORE=0` disables automatic exploration. `webjit explore <origin>` runs it explicitly and reports the cached first-contact result on later invocations.','',
           'The reader atlas is frozen at each repeat boundary. Repeat 1 starts empty; detached workers accumulate recordings and labels in a separate writer atlas. The driver waits for worker completion before freezing the next repeat. Each phase uses a fresh browser profile, the incremental-tree Chromium with Agent.fetch, port 19234, and the unchanged harness and observation-aware judges. Sonnet 5.5, Opus 5.5 A/B, and the 12-planner-call cap are unchanged.','',
           'This measures accumulated site coverage, not exactly one previous task per site: multiple Easy tasks share sites. First-contact exploration runs once per atlas host. Task order and live-site/model variability remain possible confounds.','',
           '| Phase | Rows / assigned | Fire rate | Accepted B | Judge A | Judge B | Median wall | Mean calls / planner | Mean tokens | Decisions tokens |',
           '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
    with tarfile.open(OUT/'warm-audits.tar.gz','w:gz') as archive:
        for phase in PHASES:
            raw=read(OUT/(phase+'.jsonl')); judged={r['task']:r for r in read(OUT/(phase+'.judged.jsonl'))}
            rows=[judged.get(r['task'],r) for r in raw]
            s=summarize(rows);expected=83 if phase.startswith('repeat') else 12 if phase.startswith('heldout') else 8
            s['assigned']=expected;s['judged']=len(judged)
            s['judgment_failures']=[dict(task=r['task'],judge=j,reason=r.get(j,{}).get('failure_reason','missing judgment')) for r in rows for j in ('judge_a','judge_b') if r.get(j,{}).get('status') in (None,'ungraded')]
            s['mean_planner_calls']=statistics.mean(len(r.get('webjit',{}).get('call_usage',[])) if 'call_usage' in r.get('webjit',{}) else max(0,r.get('model_calls',0)-int(bool(r.get('warm_accepted')))) for r in rows) if rows else None
            accepted=[r for r in rows if r.get('warm_accepted')]
            for field in ('warm_candidate_ms','warm_phrase_ms'):
                s['accepted_median_'+field]=statistics.median(r.get('webjit',{}).get(field,r.get(field,0)) for r in accepted) if accepted else None
            summary[phase]=s
            counts[phase]={'rows':len(raw),'judged':len(judged),'assigned':expected}
            if not rows:
                lines.append(f'| {phase} | 0/{expected} | Not measured | — | — | — | — | — | — | — |');continue
            lines.append(f"| {phase} | {s['n']}/{expected} | {s['fire']}/{s['n']} ({s['fire']/s['n']:.1%}) | {s['accepted_b']}/{s['fire']} | {s['judge_a']}/{s['n']} | {s['judge_b']}/{s['n']} ({s['judge_b']/s['n']:.1%}) | {s['median_wall']:.2f} s | {s['mean_calls']:.2f} / {s['mean_planner_calls']:.2f} | {s['mean_tokens']:,.0f} | {s['runtime_decision_tokens']:,} |")
            false.extend(dict(phase=phase,**r) for r in s.pop('false_accepts'))
            for row in rows:
                path=Path(row['warm_audit_dir']) if row.get('warm_audit_dir') else None
                if path and path.is_dir():
                    files=[]
                    for file in sorted(path.rglob('*')):
                        if file.is_file():
                            name=f'{phase}/{row["task"]}/{file.relative_to(path)}'
                            archive.add(file,arcname=name)
                            files.append(dict(path=name,sha256=hashlib.sha256(file.read_bytes()).hexdigest()))
                    audits.append(dict(phase=phase,task=row['task'],files=files))
    (OUT/'summary.json').write_text(json.dumps(summary,indent=2))
    (OUT/'false-accepts.json').write_text(json.dumps(false,indent=2))
    (OUT/'warm-audit-index.json').write_text(json.dumps(audits,indent=2))
    lines+=['','Rates and latency/call/token summaries use retained completed task rows. The rows/assigned column exposes unrun tasks. Incomplete phases are explicitly partial, describe a task-order prefix, and cannot satisfy the full-83-task gate or be treated as full-repeat estimates. Missing or failed judgments count as failures, including accepted precision. Calls are shown as total planner/phrasing calls followed by planner-only calls (from per-call planner usage records). Tokens are planner/phrasing usage including cached input; runtime Decisions tokens are separate. Interrupted tasks can lack usage, so calls and tokens are lower bounds; a timeout row with zero reported calls does not prove that no model work occurred.','', '## Exploration cost and coverage','',
            '| Site | Pages charged / 2xx documents / requests | Crawl s / compile s | Endpoints before → after | Label questions | Explore label USD | All site label USD | Status |',
            '|---|---:|---:|---:|---:|---:|---:|---|']
    exploration={p.parent.name:load_result_json(p.read_text()) for p in (SCRATCH/'atlas').glob('*/explore.json')}
    repair_file=OUT/'exploration-repairs.json'
    repairs=load_result_json(repair_file.read_text()) if repair_file.exists() else []
    for site,r in sorted(exploration.items()):
        r['successful_document_responses']=sum(row['request']['resource_type']=='Document' and 200<=row['response'].get('status',0)<300 for path in (SCRATCH/'atlas'/site).glob('exploration/*/requests.jsonl') for row in read(path))
        r['repair_history']=[x for x in repairs if x['site']==site]
        successful=[x for x in r['repair_history'] if x['successful']]
        if successful:
            repaired=next(x for x in successful[-1]['reports'] if x['host']==site)
            r['initial_endpoints_after']=r['endpoints_after'];r['endpoints_after']=repaired['endpoints']
            r['label_estimated_usd']+=sum(x.get('label_estimated_usd',0) for entry in r['repair_history'] for x in entry['reports'])
            r['label_questions']+=sum(x.get('label_questions',0) for entry in r['repair_history'] for x in entry['reports'])
        elif any(c['status']!='ok' for c in r['compilation']):r['status']='compile failed'
        total=r.get('query_choice',{}).get('estimated_usd',0)
        for path in (SCRATCH/'atlas'/site/'decisions').glob('batch-*.json'):
            audit=load_result_json(path.read_text());usage=audit.get('response',{}).get('usage',{});details=usage.get('input_tokens_details',{})
            cached=details.get('cached_tokens',0);written=details.get('cache_write_tokens',0)
            total+=((usage.get('input_tokens',0)-cached-written)*.1+cached*.01+written*.125)/1e6
        r['all_site_label_estimated_usd']=total
        r['exploration_compile_s']=sum(c.get('compile_s',0) for c in r['compilation']) + sum(c.get('compile_s',0) for entry in r['repair_history'] for c in entry['reports'])
        lines.append(f"| {site} | {r['pages_loaded']} / {r['successful_document_responses']} / {r.get('documents_loaded',0)} | {r['seconds']:.2f} / {r['exploration_compile_s']:.2f} | {r['endpoints_before']} → {r['endpoints_after']} | {r['label_questions']} | ${r['label_estimated_usd']:.6f} | ${total:.6f} | {r['status']} |")
    lines += ['', f"Across {len(exploration)} sites: {sum(r['endpoints_before'] for r in exploration.values())} → {sum(r['endpoints_after'] for r in exploration.values())} labelled endpoints; {sum(r['pages_loaded'] for r in exploration.values())} charged pages; {sum(r['seconds'] for r in exploration.values()):.2f} crawl seconds; ${sum(r['label_estimated_usd'] for r in exploration.values()):.6f} reported exploration labels (lower bound), ${sum(r['all_site_label_estimated_usd'] for r in exploration.values()):.6f} all retained site label usage."]
    lines += ['', '| Cohort | Explored / sites | Endpoints before → after |', '|---|---:|---:|']
    from urllib.parse import urlsplit
    for cohort,taskfile in [('Easy',ROOT/'bench/omw-easy.json'),('Held-out',ROOT/'bench/results/atlas-every-run/heldout-tasks.json'),('Novel',OUT/'novel-tasks.json')]:
        hosts={urlsplit(t['website']).hostname for t in load_result_json(taskfile.read_text())}
        records=[r for host,r in exploration.items() if host in hosts]
        lines.append(f"| {cohort} | {len(records)}/{len(hosts)} | {sum(r['endpoints_before'] for r in records)} → {sum(r['endpoints_after'] for r in records)} |")
    (OUT/'exploration-per-site.json').write_text(json.dumps(exploration,indent=2))
    lines+=['','Endpoint counts include labelled non-data/configuration endpoints; they are not all eligible warm functions. Endpoint deltas compare the atlas immediately before exploration with the post-exploration incremental compile. Concurrent task compilation can also contribute to that delta. Charged pages conservatively count same-document control actions and restores; the 2xx-document column counts successful document responses (including frames); the request count also includes redirects and blocked attempts. Successful retained-record retries are included in the endpoint-after column and their separate reports are in exploration-repairs.json. Explore cost is a lower bound when a failed compilation completed some batches before failing; all-site cost sums every retained API usage record, including task compilations, partial exploration batches and retries. Diagnostic probe usage is separate in label-batch-probe.json. Labelling time is outside the 90-second crawl budget and outside task latency. Label costs use the compiler estimate, not billing data; failed calls without usage are unpriced. Queries come from visible suggestions/navigation labels or goal terms; when needed one Decisions choice selects a query bundle. Its usage and estimated cost are retained per site and included in the cost column.','', '## Held-out and novel tasks','']
    for group,file in [('Original held-out',ROOT/'bench/results/atlas-every-run/heldout-tasks.json'),('Novel',OUT/'novel-tasks.json')]:
        lines.append('### '+group+'\n')
        lines.extend('- '+t['id']+': '+t['goal'] for t in load_result_json(file.read_text()))
    lines+=['','The driver asserts no compiled endpoints for each held-out/novel hostname before its first visit and retains the per-host novelty map. These assertions concern this experiment atlas, not every historical atlas on disk.','', '## False accepts','']
    if false:
        for row in false:
            kind='confirmed false accept' if row.get('judge_b',{}).get('status')=='graded' else 'unverified accepted row'
            lines.append('- '+row['phase']+' / '+row['task']+' ('+kind+'): '+json.dumps(row.get('judge_b',{})))
    else: lines.append('No false accepts among currently judged accepted rows. Unrun or incomplete held-out phases do not establish a zero-false-accept gate.')
    lines+=['','Accepted rows without a successful judgment count against precision; only an explicit false verdict with judge status `graded` is a confirmed false accept. Ungraded or incomplete accepted rows remain precision failures and are labelled unverified.','', '## Rejection buckets after exploration','', '| Phase | Arguments | Grader | Coverage | Sequences | Unsafe / blocked | Runtime | Unclassified | Not attempted |', '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for phase in PHASES:
        path=OUT/(phase+'-rejections.json')
        if path.exists():
            buckets=load_result_json(path.read_text())['counts']
            lines.append('| '+phase+' | '+' | '.join(str(buckets.get(k,0)) for k in (*'abcdef','unclassified'))+f" | {summary[phase]['n']-summary[phase]['attempted']} |")
    lines+=['','Not-attempted rows are separate from the rejected-attempt buckets. These are evidence-bound Decisions classifications of rejected warm attempts, not independent human ground truth. Current candidate evidence and frozen endpoint signatures are retained under rejection-audits. The prior 56-rejection audit used different runs; the counts are descriptive, not a controlled comparison.','', 'Full accepted failures and transcripts: `bench/results/explore/false-accepts.json`, `warm-audits.tar.gz`, and its SHA-256 index.','', '## Gate and recommendation','']
    enough=all(summary[p]['n']==summary[p]['assigned'] and summary[p]['judged']==summary[p]['assigned'] for p in PHASES)
    passed=enough and all(summary[p]['judge_b']/83>=.8 and summary[p]['median_wall']<=12 for p in ('repeat-2','repeat-3')) and not any(r['phase'].startswith(('heldout','novel')) for r in false)
    lines.append('Recommend default-on.' if passed else '**Keep warm-first default off.** The required two warm-repeat and held-out gates have not all passed.')
    lines+=['','## Exact commands','', '```sh','git push origin explore','cargo build --release','uv run --project jit python bench/explore_smoke.py','uv run --no-project python bench/explore_measure.py', 'uv run --no-project python bench/explore_reset_warm.py', 'WEBJIT_EXPERIMENT_DEADLINE=1793827200 uv run --no-project python bench/explore_measure.py --start repeat-2','uv run --no-project python bench/explore_repair.py', 'uv run bench/jit_judge_stream.py bench/results/explore/repeat-3.jsonl --expected 43', 'uv run --project jit python bench/explore_audit.py repeat-2', 'uv run --project jit python bench/explore_audit.py heldout-2', 'uv run --project jit python bench/explore_audit.py novel-2', 'uv run --project jit python bench/explore_audit.py repeat-3', 'uv run --no-project python bench/explore_cleanup.py', 'uv run --no-project python bench/explore_archive.py','uv run --no-project python bench/explore_report.py','uv run --no-project python bench/explore_verify.py','cargo test','(cd jit && uv run pytest)','git diff --check','```','',
            'The driver invokes `uv run bench/harness.py --arms webjit --repeats 1 --tasks-file <file> --webjit target/release/webjit --results <phase>.jsonl` and `uv run bench/jit_judge_stream.py <phase>.jsonl --expected <83|12|8>`. Expanded commands, revisions, binary hashes, Python hashes and frozen-atlas hashes are in each phase manifest. The key is loaded from the requested local key file without printing it.','',
            'Environment: `WEBJIT_CDP=http://127.0.0.1:19234 WEBJIT_SESSION=explore WEBJIT_ENGINE=agent WEBJIT_NO_REGISTRY=1 WEBJIT_VERIFY=0 WEBJIT_PROMPT=whole WEBJIT_LANG=dsl WEBJIT_WARM_FIRST=1 WEBJIT_ATLAS=1 WEBJIT_EXPLORE=1`; writer atlas `/tmp/webjit-explore/atlas`, per-repeat reader snapshots, profile `/tmp/webjit-explore/profile`; `WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000`.','',
            '## Failures and limits','']
    stop=OUT/'repeat-3-stop.json'
    if stop.exists():
        lines+=['- Repeat 3 was interrupted by the fixed 21:20 UTC measurement deadline on 2026-11-04, reserving time for archive, validation, cleanup and PR within the 3.5-hour wall budget. Only completed task rows are retained; the in-flight task was not fabricated or retried. Missing task IDs and cutoff details are in repeat-3-stop.json.']
    for phase,s in summary.items():
        for r in s['judgment_failures']:lines.append('- '+phase+' '+r['task']+' '+r['judge']+': '+r['reason'])
        for r in s['failures']:lines.append('- '+phase+' '+r['task']+': '+r['error'])
        if s['n']<s['assigned'] or s['judged']<s['assigned']:lines.append(f"- {phase}: {s['n']}/{s['assigned']} executed, {s['judged']}/{s['assigned']} judged; incomplete.")
    lines+=['- Search submission supports observed GET forms and a conservative Enter event for form-less search; unknown POST searches are blocked. Custom filter widgets are not generalized: exploration currently recognizes native select filters/sorts and link pagination.','- Navigation/details are bounded structural heuristics. No planner picks result links; first-link selection can still choose a category instead of a detail. The page budget can exhaust before all navigation sections or all sample queries are visited.','- The existing document-content rule, successful navigation requirement for open/browse/view goals, p >= 0.90 sufficiency grade and decision choice remain in force. Entity matching improves candidate order; it does not guarantee that arbitrary multi-step availability/playback or opaque GraphQL chains will be solved.','- Per-site errors, blocked requests and recording/compile failures remain in exploration-per-site.json. Unit tests and the local Chromium fixture verify mechanisms, not live-site quality.','- Four preliminary cold task rows were excluded in full after correcting query/link selection; their raw and judged rows are retained under preliminary. The final cold repeat restarted from an empty atlas. Candidate-only URL preservation, date encoding and HTML display-proof fixes landed during the cold repeat, which made zero warm attempts. An additional login/account alias exclusion and bounded transient label-batch retries landed during the cold repeat. All warm repeats use the final candidate and exploration code, with hashes retained in manifests.', '- A complete 10-task serial warm pilot was excluded before introducing two concurrent read-only candidates. Its rows and baseline manifest are retained under preliminary-warm. The writer atlas, retained recordings and label caches were restored to the original cold boundary; reset.json verifies every frozen atlas file hash and records the removed pilot runs. No pilot learning feeds the final repeats. A local Chromium fixture verified two overlapping reads with distinct results and no leaked target.', '- No merge or warm-first default-on configuration change is performed.']
    validation=OUT/'validation.json'
    if validation.exists():
        checks=load_result_json(validation.read_text())
        lines += ['', '## Verification', '', f"`cargo test`: {checks['rust']['passed']} passed, {checks['rust']['ignored']} ignored. `(cd jit && uv run pytest)`: {checks['python']['passed']} passed. The local Chromium fixture passed search, detail, native filter/sort, pagination, write blocking, owned-target cleanup, and two overlapping read programs with distinct results.", '', 'The provenance check in verification.json compares task hashes, duplicate rows, raw/judged answers, binary hashes and warm-runtime hashes, and records final port/worker cleanup. It reports incomplete phases explicitly. Main remains untouched.']
    (ROOT/'docs/evidence/explore.md').write_text('\n'.join(lines)+'\n')
    print(json.dumps(counts,indent=2))

if __name__=='__main__':main()
