navigate('{{base}}/json_api/index.html')
expect_text('Catalog ready')
ui = [s.lstrip('• ') for s in read_all('listitem')]
reply = fetch('{{base}}/json_api/catalog.json')
assert reply['status'] == 200
api_rows = [item['name'] + ' ' + str(item['price']) for item in reply['body']['items']]
assert ui == api_rows
done('|'.join(ui))
