navigate('{{base}}/disabled_submit/index.html')
expect_text('Ready to submit')
click('button "Submit"')
done(read('paragraph'))
