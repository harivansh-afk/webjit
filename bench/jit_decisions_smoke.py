"""Live Decisions schema smoke; no browser-agent/model benchmark run."""
from arms.jit_decisions import Decisions, route_request, verifier_request, rejection
metrics = dict(model_calls=0, model_ms=0, input_tokens=0, output_tokens=0)
client = Decisions(metrics)
route = client.ask(route_request('Find the observed item price', 'fixture.test', {'get_price': {'signature': 'get_price() -> int', 'docstring': 'Returns the observed item price'}}), 'routing')
assert route['sdk_route']['choice'] == 'get_price' and route['sdk_route']['probability'] > .6
request = verifier_request('Report the item price', ['Report the observed price'], [('price', 'The item costs $10.')], [], 'Ready. Item costs $10.', 'The item costs $999.')
answers = client.ask(request, 'verification')
assert any('answer_support' in why for why in rejection(answers, ['Report the observed price']))
print('Live Decisions routing and wrong-answer rejection passed')
