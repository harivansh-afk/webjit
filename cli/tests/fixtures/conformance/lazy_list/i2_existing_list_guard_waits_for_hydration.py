navigate('{{base}}/lazy_list/index.html')
expect('list "Inventory"')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
