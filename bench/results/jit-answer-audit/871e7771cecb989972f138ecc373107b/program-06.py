import json
rows = []
args = json.loads('[51.028, "en-CA", -114.05, 11, "metric", 2026]')
rows.append(site.list_daily(args[0], args[1], args[2], args[3], args[4], args[5]))
done(json.dumps(rows))
