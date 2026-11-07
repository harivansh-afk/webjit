navigate('{{base}}/playwright_actionability/enabled_after_delay.html')
assert js('window.arm()')
click('button Becomes enabled')
done(read('paragraph'))
