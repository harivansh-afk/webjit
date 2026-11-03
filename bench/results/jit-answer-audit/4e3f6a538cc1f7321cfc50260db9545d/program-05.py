import json
rows = []
args = json.loads('[51.028, "en-CA", -114.05, "metric"]')
rows.append(site.detail_observation_2(args[0], args[1], args[2], args[3]))
done(json.dumps(rows))
