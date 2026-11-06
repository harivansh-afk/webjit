navigate('{{base}}/spa_search/index.html')
expect('listitem')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
