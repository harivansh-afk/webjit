navigate('{{base}}/select_xhr/index.html')
select('combobox "Region"', 'West')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
