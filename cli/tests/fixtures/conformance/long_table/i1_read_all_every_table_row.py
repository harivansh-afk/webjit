navigate('{{base}}/long_table/index.html')
import re
done('\n'.join(re.findall('ROW[0-9]{4}', '\n'.join(read_all('row')))))
