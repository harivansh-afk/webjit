import json
rows = []
args = json.loads('["l", "header"]')
rows.append(site.other_stips_2(args[0], args[1]))
done(json.dumps(rows))
