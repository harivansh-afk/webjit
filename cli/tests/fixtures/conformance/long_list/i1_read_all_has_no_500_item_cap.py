navigate('{{base}}/long_list/index.html')
done('\n'.join([s.lstrip('• ') for s in read_all('listitem')]))
