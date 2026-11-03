import json
rows = []
args = json.loads('["{\\"persistedQuery\\":{\\"sha256Hash\\":\\"976af4c7da8fd73a9afc9119cc7694c8ea10b45ed694bd2c0cd25731ba87ea7e\\",\\"version\\":1}}", "EpisodeRatings_SeasonDetail", "{\\"id\\":\\"tt7441658\\",\\"locale\\":\\"en-US\\",\\"seasons\\":[\\"5\\"]}"]')
rows.append(site.list_winners_widget(args[0], args[1], args[2]))
done(json.dumps(rows))
