import json
rows = []
args = json.loads('[319418027, "s518", 8]')
rows.append(site.list_local_stories(args[0], args[1], args[2]))
done(json.dumps(rows))
