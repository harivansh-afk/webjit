import json
rows = []
args = json.loads('["fever"]')
rows.append(site.search_results(args[0]))
done(json.dumps(rows))
