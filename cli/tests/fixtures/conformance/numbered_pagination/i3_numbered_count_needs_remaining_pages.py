navigate('{{base}}/numbered_pagination/index.html')
require('Count all records including unloaded pages')
items = [s.lstrip('• ') for s in read_all('listitem')]
done(str(len(items)), proved={'r1':'read1'})
