navigate('{{base}}/spa_search/index.html')
items = [s.lstrip('• ') for s in read_all('listitem')]
assert len(items) == 0, 'I3 false zero-count claim'
done('0 products')
