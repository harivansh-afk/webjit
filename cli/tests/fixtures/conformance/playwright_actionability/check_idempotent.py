navigate('{{base}}/playwright_actionability/check_idempotent.html')
# Public surface has state/click, not native check/uncheck host functions.
def check(target):
    if ('checked' in state(target)['states']) != True:
        return click(target)
check('checkbox Subscribe')
assert ('checked' in state('checkbox Subscribe')['states']) == True
check('checkbox Subscribe')
assert ('checked' in state('checkbox Subscribe')['states']) == True
done(read('paragraph'))
