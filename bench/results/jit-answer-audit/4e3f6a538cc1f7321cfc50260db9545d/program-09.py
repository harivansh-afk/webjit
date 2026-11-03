import json
rows = []
args = json.loads('[]')
rows.append(site.list_playlists())
done(json.dumps(rows))
