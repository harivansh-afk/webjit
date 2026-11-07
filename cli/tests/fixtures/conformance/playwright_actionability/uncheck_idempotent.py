navigate('{{base}}/playwright_actionability/uncheck_idempotent.html')
# Public surface has state/click, not native check/uncheck host functions.
def uncheck(target):
    if ('checked' in state(target)['states']) != False:
        return click(target)
uncheck('checkbox Subscribe')
assert ('checked' in state('checkbox Subscribe')['states']) == False
uncheck('checkbox Subscribe')
assert ('checked' in state('checkbox Subscribe')['states']) == False
done(read('paragraph'))
