navigate('{{base}}/infinite_scroll/index.html')
for i in range(4):
    scroll(900)
expect_text('All records loaded')
done('|'.join([s.lstrip('• ') for s in read_all('listitem')]))
