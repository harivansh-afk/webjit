import json
rows = []
args = json.loads('[15, 51.028, "en-CA", -114.05, 0, "metric"]')
rows.append(site.list_longterm(args[0], args[1], args[2], args[3], args[4], args[5]))
done(json.dumps(rows))
