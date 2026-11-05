#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Export every historical 12-call row and the manually reviewed primary diagnosis."""
from result_compat import loads as load_result_json
import collections
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Primary causes are mutually exclusive; notes preserve secondary loop mechanisms.
CLASS = {
 (1,'005'): ('executor', 'Qatar: calls 4-5 obscured; 8/10 offscreen baggage control; 9 wrong link role; 11 offscreen heading. Homepage -> Help -> animals page, never allowance.'),
 (1,'246'): ('executor', 'Recreation: selected-state syntax, invalid node IDs, missing sort/heading/dialog. Returns on call 12, but both judges fail; not an empty cap.'),
 (1,'26a'): ('search', 'Healthgrades: location selection fails; resets to root at 6, stays there through 10, reaches Columbus results at 11-12 but never finishes telehealth filter.'),
 (1,'3dc'): ('executor', 'SHEIN: calls 6-8 and 10-12 obscured category expansion on Automotive; 3 wrong navigation selector; never reaches Car Jack.'),
 (1,'461'): ('other', 'NYSE: progressive exploration through Regulation and search to Rule 605; calls 10-12 read page/table/July links, all omit return. Trace URLs often truncated away.'),
 (1,'5e1'): ('other', 'SeatGeek: Help footer offscreen twice, then error pages at /help and root. Alternates missing tool with guards on an empty error page. No captured bot/login marker establishes a wall.'),
 (1,'662'): ('other', 'Wanderlog: destination autosuggest failures, then road-trip navigation. Returns on call 12; judge B passes. Productive late progress, not an empty cap.'),
 (1,'95c'): ('executor', 'Rotten Tomatoes: repeated invalid all selectors (1/2/5/7/9), absent TV heading and final regex miss. Main/navigation/footer reads interrupt the selector loop.'),
 (1,'99d'): ('blocked', 'BoardGameGeek: Just a moment / Performing security verification throughout; missing tool calls alternate with failed Hotness/Browse guards and repeated status reads.'),
 (1,'9bb'): ('blocked', 'Google Shopping: search redirects to /sorry; same Nest Hello guard repeatedly fails. Root retry returns to same traffic wall; missing tool and document reads alternate.'),
 (1,'9f1'): ('search', 'Redfin: variations of St Augustine do not select the destination; repeated URL guards on /real-estate-agents, then obscured suggestions. Last program navigates farther but has no return.'),
 (1,'bb3'): ('other', 'ICLR: menu/year exploration misses 2016; resets root at 5/9, wanders to 2026 and Downloads. Different pages, not a strict two-page cycle or root every call.'),
 (1,'bbb'): ('search', 'NBA: Chris Paul absent from current-season rows; invalid All selection followed by pagination/regex misses. Multiple new table reads, entity never found.'),
 (1,'c21'): ('guard', 'Thumbtack: Every week radio absent at 5/6/11 on instant-results; intervening modal obscuration at 7/8. Root retry at 12 repeats search without resolving weekly requirement.'),
 (1,'cad'): ('executor', 'Adopt-a-Pet: textbox role mismatch and offscreen Location/Charlottesville, disabled Loading button; keyboard workaround reaches search interstitial at 12 but old textbox guard fails.'),
 (1,'d71'): ('executor', 'Apple: offscreen global/local navigation and missing Tech Specs link repeat; scroll/read detours never expose requested page.'),
 (1,'db1'): ('blocked', 'Google Shopping: search -> /sorry traffic wall; root retries at 3/6/8 and category navigation still end at /sorry. Repeated missing tool calls.'),
 (1,'e24'): ('search', 'Google Finance: obsolete search labels; moves into #research; root navigation refused, Home obscured, asks new chat UI for WWE without extracting stock history.'),
 (2,'005'): ('no_reads', 'Qatar: missing-return loop; calls 9/10 reread baggage/allowance links and add only empty values after root/animals navigation. Calls 1/2/4/6/11 also fail selectors/actions/guards; final navigation read at 12 again omits return.'),
 (2,'20a'): ('executor', 'StubHub: Edit/searchbox/textbox/combobox absent; search/location controls obscured and Charlottesville text offscreen. Cannot set Las Vegas.'),
 (2,'271'): ('executor', 'Best Buy: three obscured search attempts, menu route, bad checked-state guards. Recovers and returns at 12; both judges pass. Not an empty cap.'),
 (2,'29b'): ('search', 'Google Finance Microsoft: legacy search labels and MSFT URL guard fail; #research reads, denied root reset, obscured Home. Eventually clicks option on call 12 but omits return.'),
 (2,'3dc'): ('executor', 'SHEIN: Automotive expansion controls obscured repeatedly; wrong navigation x3 selector; last Car Jack link still absent.'),
 (2,'461'): ('other', 'NYSE: reaches Rule 605 at 7, repeatedly extracts July 2024 links/table at 8-12; link reads resolve to page URL, row selector absent, excessive indexed link reads fail. New reads exist; cannot certify no-new-values from truncated trace.'),
 (2,'662'): ('other', 'Wanderlog: navigation/autosuggest exploration 1-8, then Road trip -> route -> drive at 9-11; headings read at 12 without return. Productive late navigation still exhausts cap.'),
 (2,'99d'): ('blocked', 'BoardGameGeek: security verification throughout; failed negated verification and Hotness guards, missing tools, repeated main reads.'),
 (2,'9bb'): ('blocked', 'Google Shopping: Nest Hello searches return /sorry; root retries 3/7/11, same guard, repeated unusual-traffic reads and missing tools.'),
 (2,'bbb'): ('search', 'NBA: wrong All combobox, missing Chris Paul rows; navigates to players at 9, name search still empty, historic toggle at 12; no return.'),
 (2,'d71'): ('executor', 'Apple: offscreen Mac/local-nav controls and missing Tech Specs repeat; list/article reads and large scrolls cannot locate destination.'),
 (2,'db1'): ('blocked', 'Google Shopping: Screen size guard fails at /sorry, root/category alternative also lands at traffic wall; final notice read, no return.'),
 (2,'e24'): ('search', 'Google Finance WWE: obsolete selectors, #research, refused root navigation and obscured Home; new Ask anything chat rather than quote search; no proven stock history.'),
}
LABELS = {'guard':'Same guard on same page', 'no_reads':'Missing return with no new reads', 'alternating':'Alternating two pages', 'blocked':'Bot wall or login', 'root':'Root navigation every call', 'search':'Search never finds entity', 'executor':'Repeated executor errors', 'other':'Other (see per-row notes)'}

def main():
    out = ROOT/'bench/results/cap-loops'
    out.mkdir(parents=True, exist_ok=True)
    records, errors, sources = [], [], {}
    for repeat in (1,2):
        path = ROOT.parent/'vision-fallback'/f'bench/results/vision-fallback/off-r{repeat}.judged.jsonl'
        sources[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
        for row in map(load_result_json,path.read_text().splitlines()):
            if row.get('error'):
                errors.append({k:row.get(k) for k in ('task','repeat','task_definition','error','wall_s')})
            if row.get('model_calls') != 12: continue
            category, note = CLASS[repeat,row['task'][:3]]
            calls=[]
            reasons={d['call']:d['reason'] for d in row['webjit']['deopts']}
            for trace in row['trace']:
                if trace.get('kind') != 'webjit_program': continue
                calls.append({'call':trace.get('call'), 'reason':reasons.get(trace.get('call'),'terminal return'),
                    'urls_in_trace':re.findall(r'^url (.+)$',trace.get('tool_result',''),re.M), **trace})
            records.append({'repeat':repeat,'task':row['task'],'goal':row['task_definition']['goal'],
                'completed':row['completed'],'empty_answer':not row['answer'].strip(), 'category':category,
                'assessment':note, 'calls':calls, 'programs':row['webjit']['programs'],
                'judge_b':row['judge_b']['verdict']})
    assert len(records)==31 and sum(r['empty_answer'] for r in records)==28
    (out/'historical-audit.json').write_text(json.dumps(dict(sources=sources,rows=records,errors=errors),ensure_ascii=False,indent=2)+'\n')
    lines=['| Primary classification | R1 empty caps | R2 empty caps | All 12-call rows |','|---|---:|---:|---:|']
    for key,label in LABELS.items():
        counts=[sum(r['category']==key and r['repeat']==n and r['empty_answer'] for r in records) for n in (1,2)]
        lines.append(f'| {label} | {counts[0]} | {counts[1]} | {sum(r["category"]==key for r in records)} |')
    lines+=['| **Total** | **16** | **12** | **31** |','','| Repeat / task ID | Primary cause | Audit |','|---|---|---|']
    for r in records:
        lines.append(f'| {r["repeat"]} / `{r["task"]}` | {LABELS[r["category"]]} | {r["assessment"]} |')
    (out/'audit-table.md').write_text('\n'.join(lines)+'\n')

if __name__=='__main__': main()
