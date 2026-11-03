import json
rows = []
args = json.loads('["{\\"persistedQuery\\":{\\"sha256Hash\\":\\"2a375844cd5537a920b43e49cdc95896542dc46aa8429e66b407bbe8a749b9c0\\",\\"version\\":1}}", "NavBarFlyoutCTA", "{\\"isLoggedIn\\":false}"]')
rows.append(site.list_nav_bar_flyout_cta(args[0], args[1], args[2]))
done(json.dumps(rows))
