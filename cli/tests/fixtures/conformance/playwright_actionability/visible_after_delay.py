navigate('{{base}}/playwright_actionability/visible_after_delay.html')
assert js('window.arm()')
click('button Becomes visible')
done(read('paragraph'))
