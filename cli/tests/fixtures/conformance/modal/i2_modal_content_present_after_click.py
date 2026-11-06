navigate('{{base}}/modal/index.html')
click('button "Open details"')
expect('dialog "Details"')
done(read('paragraph'))
