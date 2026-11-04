"""Apply reviewed rejection diagnoses to the final warm attempts, preserving exceptions."""
import collections
import gzip
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
OUT=ROOT/'bench/results/fire-rate'
# Reviewed against fresh rows and transcripts; baseline diagnoses remain where the
# same missing page/function/sequence persists. Runtime interruptions take precedence.
REVIEWED={
    'b320c68bffc1f3c7f2a8dc9d5478fb27':('f','All three attempted programs, including the correct Zelda detail endpoint, time out before rows return.'),
    'b922508886ded315c9835457a6eb43ea':('d','Correct filtered job rows are fetched, but browsing/displaying the filtered page is not established; this missing navigation also caused the first-repeat false accept under Judge B.'),
    'c39d6c245f8243993e707d54d2f4acec':('c','Only general site content and status execute; Ahri champion detail and its ordered skin list are missing from the usable SDK.'),
    'fcf4952d2a1d80ea505c555c3c3b54e7':('d','The advanced-search form is fetched with used and ZIP, but BMW, cylinders, year, price, mileage and cheapest ordering are not applied to retrieve matching listings.'),
    '824eb7bb0ef1ce40bfd49c12182d9428':('a','Catalog search runs with Color:Black and TopRated:5 Color:Black strings, but returned products do not enforce the requested black color and five-star constraint; filter encoding remains wrong or incomplete.'),
    '1ab384fb3a791edfb410213cc6b82151':('d','Simulation search/listing data does not configure the nucleus or trigger proton-emission decay in the simulation.'),
    'c801d1c951f59297f526bab84fa86c6e':('d','Title search and store content execute, but award-winner resolution followed by latest negative reviews with over-100-hour filtering is not performed.'),
    '2c8ef01a92c71ba9ef2e59bb17eea2b3':('e','Adding a Mac Studio to the cart is a write outside read-only replay; returned catalog IDs also describe unrelated products and location calls are blocked.'),
    'fb7b4f784cfde003e2548fdf4e8d6b4f':('c','Only marketplace content executes; the submission-of-releases overview/help page is absent from the usable SDK.'),
    'd730f4ff450da1bd60a836163736ef6a':('c','The SDK exposes homepage, autocomplete, store and placement data, not constrained shoe results with most-helpful reviews; placement and async calls also return 403.'),
    '5d542a7ec1fa142ba73cc87d970caf39':('c','CVPR 2022 publication search executes, but the rows contain bibliographic links rather than citation counts or a citation-ranking endpoint.'),
    'c2153fc053112e89c2f103869c4d6890':('a','House-cleaning category is selected, but search_bar_results retains an empty query and default ZIP 22903; requested ZIP 10001 and weekly frequency are not established in the search rows.'),
    'e7f6cca9a8875f98fee3b711ead3a444':('b','The linked user comments page is fetched and explicitly states that this user has no comments yet; p=.75 rejects this sufficient empty-result evidence.'),
    '2532fd402d3c741b79894e6ff2269f53':('d','The ZIP-filtered search now leads to electrician profiles, but the requested proximity/service-area proof remains insufficient.'),
    '4c572a627b53b0f9a734ab37f21819b8':('f','The apa category and numeric filters are now valid, but the generated SDK projects filter controls instead of apartment result items; bathroom filtering is also missing.'),
    'bd1e3770b7181f6fce9c35e18caa9785':('f','The bbb category, query and duplicate flag are now valid, but the generated SDK projects filter controls instead of service listings.'),
    '246d654fab7c31d9651007e39e75f74f':('d','Rating=5 and MOST_HELPFUL are now separate and correctly encoded; review opening/ordered evidence still falls below the gate.'),
    '4e3f6a538cc1f7321cfc50260db9545d':('d','ZIP search returns a location code, but that code is not chained into the location/observation call. The numeric conversion crash is gone.'),
    '871e7771cecb989972f138ecc373107b':('d','Vancouver hourly observations execute; the next-seven-day forecast retrieval is still missing. The numeric conversion crash is gone.'),
    'f389398d2eeb29e5571e00439c57eb76':('c','Weather forecast calls execute, but no usable climate-news response is returned. The numeric conversion crash is gone.'),
    '662ae0f2d3ac851dbcdd245f908277e3':('b','The linked Yellowstone-to-Las-Vegas page is now fetched and has ordered Best stops headings; it is still rejected. Bounded grading evidence can omit late facts.'),
    '627f7a18d85f29a687234f1ade4585c2':('a','League-leader call retains PTS rather than the blocked-shots metric; the generic all-player table is not reduced to the requested leader.'),
    '9829f3087ab1f9c8eba6b6dd2b831d25':('d','Video/watch metadata does not prove starting playback of the latest NBA TV video.'),
    'bbbc243b4f18a7a897f0bc84e11d293f':('d','The current-season all-player table does not contain Chris Paul; a player-specific lookup/season-absence check is missing.'),
}


def main():
    baseline={r['task']:r for r in json.loads(gzip.decompress((OUT/'audit.json.gz').read_bytes()))}
    output={}
    for phase in ('repeat-1','repeat-2','heldout-1','heldout-2'):
        rows=[]
        for raw in (OUT/(phase+'.jsonl')).read_text().splitlines():
            row=json.loads(raw)
            if not row.get('warm_attempted') or row.get('warm_accepted'):continue
            path=Path(row['warm_audit_dir'])/'result.json' if row.get('warm_audit_dir') else None
            result=json.loads(path.read_text()) if path and path.exists() else {}
            errors=result.get('errors',[])
            task=row['task']
            if any('open goal lacks' in e for e in errors):
                bucket,reason='d','Sufficient-looking rows have no fetched target that can prove the requested open action.'
            elif errors or not result:
                bucket,reason='f','Runtime interruption: '+str(errors or row.get('warm_error'))
            elif task in REVIEWED:bucket,reason=REVIEWED[task]
            elif task in baseline:bucket,reason=baseline[task]['bucket'],baseline[task]['rationale']
            else:raise ValueError('Needs fresh hand classification: '+phase+' '+task+' '+row['task_definition']['goal'])
            rows.append(dict(task=task,goal=row['task_definition']['goal'],bucket=bucket,rationale=reason,
                             p=result.get('p'),errors=errors,audit=f'{phase}/{task}/result.json'))
        output[phase]=dict(counts=dict(sorted(collections.Counter(r['bucket'] for r in rows).items())),n=len(rows),rows=rows)
    (OUT/'rejection-buckets.json').write_text(json.dumps(output,indent=2))
    print(json.dumps({k:{x:v[x] for x in ('counts','n')} for k,v in output.items()},indent=2))

if __name__=='__main__':main()
