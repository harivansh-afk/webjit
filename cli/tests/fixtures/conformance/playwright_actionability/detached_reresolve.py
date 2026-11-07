navigate('{{base}}/playwright_actionability/detached_reresolve.html')
expect('button Save replacement')
click('button Save replacement')
done(read('paragraph'))
