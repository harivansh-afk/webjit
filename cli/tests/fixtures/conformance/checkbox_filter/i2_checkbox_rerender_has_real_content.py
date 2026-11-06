navigate('{{base}}/checkbox_filter/index.html')
click('checkbox "Open box only"')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
