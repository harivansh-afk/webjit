navigate('{{base}}/duplicate_links/index.html')
links = [r for r in read_lines('main') if r['role'] == 'link']
assert links[1]['href'].endswith('/beta.html')
click('link "Details" @2')
done(read('paragraph'))
