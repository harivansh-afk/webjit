navigate('{{base}}/infinite_scroll/index.html')
while not exists('text "All records loaded"'):
    scroll(900)
expect_text('All records loaded')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
