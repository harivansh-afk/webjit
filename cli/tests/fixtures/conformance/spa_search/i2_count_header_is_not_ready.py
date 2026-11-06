navigate('{{base}}/spa_search/index.html')
expect('list "Results"')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
