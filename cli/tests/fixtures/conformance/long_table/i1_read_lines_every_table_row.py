navigate('{{base}}/long_table/index.html')
cells = [r['name'] for r in read_lines('table') if r['role'] == 'cell' and r['name'].startswith('ROW')]
done('\n'.join(cells))
