import json
rows = []
args = json.loads('[51.028, "en-ca", -114.05]')
rows.append(site.detail_observation(args[0], args[1], args[2]))
done(json.dumps(rows))
