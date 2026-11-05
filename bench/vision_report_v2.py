"""Report the revised trigger/JSON pair without mixing earlier controls."""
import json
from pathlib import Path
from statistics import median
import vision_report as report

FOLDER = Path(__file__).resolve().parent / 'results/vision-fallback-v2'
report.FOLDER = FOLDER


def summarize(rows):
    stats = report.summarize(rows)
    known = [r for r in rows if 'bdu' in r]
    stats.update(
        ungraded_A=sum(r.get('judge_a', {}).get('status') == 'ungraded' for r in rows),
        ungraded_B=sum(r.get('judge_b', {}).get('status') == 'ungraded' for r in rows),
        format_responses=sum(r.get('vision_format_responses', 0) for r in known),
        format_rejections=sum(r.get('vision_format_rejections', 0) for r in known),
        format_retries=sum(r.get('vision_format_retries', 0) for r in known),
        second_eof_triggers=sum(r.get('vision_trigger_reason') == 'second deopt: program ended without return' for r in known),
    )
    stats['format_rejection_rate'] = (stats['format_rejections'] / stats['format_responses']
                                    if stats['format_responses'] else None)
    return stats


def main():
    data = {arm: report.load(arm, 1) for arm in ('off', 'on')}
    stats = {arm: summarize(rows) for arm, rows in data.items()}
    print('| Arm | Attempted | Judge A | Judge B | Median wall s | Calls median / total | Planner tokens | Vision tokens | Vision JPEG bytes | Triggered | CLI usage rows |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
    for arm, s in stats.items():
        print(f"| {arm} | {s['rows']}/83 | {s['A']}/{s['rows']} | {s['B']}/{s['rows']} | {report.fmt(s['wall'])} | {report.fmt(s['calls_median'])} / {s['calls']} | {s['planner_tokens']:,} | {s['vision_tokens']:,} | {s['image_bytes']:,} | {s['triggered']}/{s['rows']} | {s['usage_rows']}/{s['rows']} |")
    off = {r['task']: r for r in data['off']}
    triggered = [r for r in data['on'] if r.get('vision_triggered') is True and r['task'] in off]
    untouched = [r for r in data['on'] if r.get('vision_triggered') is False and r['task'] in off]
    subset = {'count': len(triggered), 'B_off': sum(report.passed(off[r['task']], 'b') for r in triggered),
              'B_on': sum(report.passed(r, 'b') for r in triggered),
              'ids': [r['task'] for r in triggered]}
    fast = {'count': len(untouched),
            'wall_off': report.med([off[r['task']].get('wall_s') for r in untouched]),
            'wall_on': report.med([r.get('wall_s') for r in untouched]),
            'ids': [r['task'] for r in untouched]}
    fast['delta'] = fast['wall_on'] - fast['wall_off'] if fast['wall_on'] is not None and fast['wall_off'] is not None else None
    print(f"\nTriggered subset ({subset['count']} matched tasks): judge B **off {subset['B_off']}, on {subset['B_on']}**. Selected by on-arm trigger state, paired to the same IDs off.")
    s = stats['on']
    share = 100*s['triggered']/s['rows'] if s['rows'] else 0
    rate = 100*s['format_rejection_rate'] if s['format_rejection_rate'] is not None else None
    trigger_note = "lower bound: some trigger states unknown" if s["usage_rows"] < s["rows"] else "all trigger states known"
    print(f"\nOn-arm trigger share: **{share:.1f}%** ({trigger_note}). JSON format rejections: **{s['format_rejections']}/{s['format_responses']} ({report.fmt(rate)}%)**; **{s['format_retries']} correction calls**. Every correction counts toward the 12-call/10-vision-call caps. Denominator is received vision replies, including correction replies; transport failures without a reply are separate.")
    print(f"\nSecond-deopt trigger reasons: {stats['on']['second_eof_triggers']} missing-return deopts, {stats['on']['triggered']-stats['on']['second_eof_triggers']} other deopts.")
    print(f"\nNon-triggered matched tasks: {fast['count']}; median wall off {report.fmt(fast['wall_off'])} s, on {report.fmt(fast['wall_on'])} s, delta {report.fmt(fast['delta'])} s. This is a selected stochastic subset, not an isolated overhead measurement.")
    for arm,s in stats.items():
        print(f"\n{arm}: {s['errors']} execution errors; {s['rows']-s['usage_rows']} rows without CLI accounting; {s['vision_errors']} vision capture/transport/observation failures; {s['unknown_usage_calls']} calls without provider usage; {s['caps']} tasks reaching 12 calls; {s['step_caps']} incomplete ten-vision-call caps; {s['unjudged']} unjudged rows; {s['ungraded']} ungraded judge cells (A: {s['ungraded_A']}, B: {s['ungraded_B']}); {s['legacy_screenshot_bytes']:,} legacy planner JPEG attachment bytes (retransmissions not counted).")
    print(f"\nObserved judge B: off {stats['off']['B']}, on {stats['on']['B']}. Ungraded cells are failed closed, not treated as completed assessments.")
    print('\nDefault: **OFF**. This revised design has one paired repeat; the original default-flip requirement needs improvement on two repeats plus the matched non-triggered timing gate. Earlier-design repeats cannot supply the second repeat. Errors/blocks/ungraded judgments remain in the attempted-task denominator; token/image totals exclude unknown usage and are lower bounds.')
    (FOLDER/'summary.json').write_text(json.dumps({'arms':stats,'triggered_subset':subset,'nontriggered_subset':fast,'default_on':False},indent=2)+'\n')


if __name__ == '__main__':
    main()
