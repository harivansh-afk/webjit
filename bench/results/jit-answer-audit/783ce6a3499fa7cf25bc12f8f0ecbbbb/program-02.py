import json
rows = []
args = json.loads('["Florida internship programs"]')
rows.append(site.search_results(args[0]))
done(json.dumps(rows))
