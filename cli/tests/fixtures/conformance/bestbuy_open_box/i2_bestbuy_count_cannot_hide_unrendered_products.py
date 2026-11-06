navigate('{{base}}/bestbuy_open_box/index.html')
click('checkbox "Open box"')
expect_text('7 results')
text = read('main')
assert text.count('Open box model') == 7
done('7 products; $700; $760')
