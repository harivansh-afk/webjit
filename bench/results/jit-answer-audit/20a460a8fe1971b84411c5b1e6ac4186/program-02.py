import json
rows = []
args = json.loads('[405121]')
rows.append(site.detail_grouping(args[0]))
done(json.dumps(rows))
