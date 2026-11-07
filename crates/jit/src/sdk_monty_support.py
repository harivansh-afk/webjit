def _validate(value, schema, path='$'):
    if 'anyOf' in schema:
        for choice in schema['anyOf']:
            try:
                _validate(value, choice, path)
                return
            except ValueError:
                pass
        raise ValueError('SDK schema mismatch at ' + path + ': no matching schema alternative')
    kinds = schema.get('type', [])
    if isinstance(kinds, str): kinds = [kinds]
    actual = ('null' if value is None else 'boolean' if isinstance(value, bool) else
              'integer' if isinstance(value, int) else 'number' if isinstance(value, float) else
              'string' if isinstance(value, str) else 'object' if isinstance(value, dict) else
              'array' if isinstance(value, list) else 'unknown')
    if kinds and actual not in kinds and not (actual == 'integer' and 'number' in kinds):
        raise ValueError('SDK schema mismatch at ' + path + ': expected ' + str(kinds) + ', got ' + actual)
    if isinstance(value, dict):
        for key in schema.get('required', []):
            if key not in value: raise ValueError('SDK schema mismatch at ' + path + ': missing ' + key)
        for key, sub in schema.get('properties', {}).items():
            if key in value: _validate(value[key], sub, path+'.'+key)
    if isinstance(value, list):
        for i, item in enumerate(value): _validate(item, schema.get('items', {}), path+'['+str(i)+']')


def _quote(value):
    if isinstance(value, bool): value = 'true' if value else 'false'
    return ''.join(chr(b) if (65<=b<=90 or 97<=b<=122 or 48<=b<=57 or b in (45,46,95,126))
                   else '%'+format(b, '02X') for b in str(value).encode('utf-8'))


def _json(value):
    if value is None: return 'null'
    if value is True: return 'true'
    if value is False: return 'false'
    if isinstance(value, str):
        return '"'+''.join('\\"' if c=='"' else '\\\\' if c=='\\' else '\\u'+format(ord(c),'04x') if ord(c)<32 else c for c in value)+'"'
    if isinstance(value, (int,float)): return str(value)
    if isinstance(value, list): return '['+','.join(_json(v) for v in value)+']'
    if isinstance(value, dict): return '{'+','.join(_json(str(k))+':'+_json(v) for k,v in value.items())+'}'
    raise ValueError('Unsupported JSON parameter type')


def _path(value, path):
    for part in path:
        if not isinstance(value, dict) or part not in value: return None
        value = value[part]
    return value


def _invoke(endpoint, values, row_type, with_response=False):
    if endpoint['origin'] not in endpoint.get('observed_origins',[endpoint['origin']]):
        raise ValueError('Unobserved origin')
    path = endpoint['template'].split('?')[0]
    query = []
    body = endpoint.get('body')
    if endpoint.get('graphql'):
        graph = dict(endpoint['graphql'])
        if 'variables' in graph:graph['variables'] = dict(graph.get('variables') or {})
    for p, value in zip(endpoint['params'], values):
        expected = p['type']
        valid = {'int': isinstance(value,int) and not isinstance(value,bool),
                 'float': isinstance(value,(int,float)) and not isinstance(value,bool),
                 'bool': isinstance(value,bool), 'str':isinstance(value,str),
                 'list':isinstance(value,list), 'dict':isinstance(value,dict), 'object':True}
        if not valid.get(expected, False): raise ValueError('Invalid parameter type: '+p['name'])
        if p['location']=='path':
            if str(value) in ('.','..'): raise ValueError('Dot path segment')
            path = path.replace('{'+p['name']+'}', _quote(value))
        elif p['location']=='query':
            for v in value if isinstance(value,list) else [value]:
                query.append(_quote(p['name'])+'='+_quote(v))
        elif p['location']=='body': graph.setdefault('variables',{})[p['name']] = value
    if endpoint.get('graphql'):
        if endpoint['method'] == 'GET':
            for key in graph:
                value = graph[key]
                query.append(_quote(key)+'='+_quote(value if isinstance(value,str) else _json(value)))
            body = None
        else: body = _json(graph)
    url = endpoint['origin']+path+('?'+'&'.join(query) if query else '')
    response = _sdk_fetch(endpoint['id'], url, endpoint['method'], body)
    if endpoint.get('response_format')=='html-lift':
        response=lift_html(response,url)
    if endpoint.get('graphql') and isinstance(response,dict) and response.get('errors'):
        raise ValueError('GraphQL response contains errors')
    _validate(response, endpoint['response_schema'])
    rows = _path(response, endpoint['row_path'])
    if not isinstance(rows, list): rows = [rows]
    result = []
    for row in rows:
        values = {f['name']: _path(row, f['path']) for f in endpoint['row_fields']}
        result.append(values)
    return _sdk_result(endpoint['id'], result)
