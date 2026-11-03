import json
rows = []
args = json.loads('["Heat", "hm_nv_srb_sm"]')
rows.append(site.search_titles(args[0], args[1]))
done(json.dumps(rows))
