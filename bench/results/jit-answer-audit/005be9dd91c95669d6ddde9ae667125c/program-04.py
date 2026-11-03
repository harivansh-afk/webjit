import json
rows = []
args = json.loads('["ALL75199970"]')
rows.append(site.detail_help(args[0]))
done(json.dumps(rows))
