import json
rows = []
args = json.loads('[false, "l", "footer"]')
rows.append(site.other_stips(args[0], args[1], args[2]))
done(json.dumps(rows))
