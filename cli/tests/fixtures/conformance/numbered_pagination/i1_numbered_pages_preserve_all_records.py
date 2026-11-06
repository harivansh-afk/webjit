navigate('{{base}}/numbered_pagination/index.html')
rows = [s.lstrip('• ') for s in read_all('listitem')]
for page in [2, 3]:
    click('link "Page ' + str(page) + '"')
    expect_text('Page ' + str(page) + ' of 3')
    rows = rows + [s.lstrip('• ') for s in read_all('listitem')]
done('|'.join(rows))
