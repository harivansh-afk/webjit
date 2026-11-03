import json
rows = []
args = json.loads('[6, 51.028, "en-CA", -114.05, "metric"]')
rows.append(site.list_shortterm(args[0], args[1], args[2], args[3], args[4]))
done(json.dumps(rows))
