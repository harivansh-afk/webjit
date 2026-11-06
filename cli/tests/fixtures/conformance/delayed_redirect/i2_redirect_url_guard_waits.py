navigate('{{base}}/delayed_redirect/index.html')
click('button "Continue"')
expect_url('*/destination.html')
done(read('paragraph'))
