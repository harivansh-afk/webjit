import json
rows = []
args = json.loads('[3]')
rows.append(site.list_stories(args[0]))
done(json.dumps(rows))
