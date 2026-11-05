"""Goal-derived argument choices and live listing-to-detail edges."""
import json
import re
from urllib.parse import urlsplit, unquote, parse_qs
from .answerability import noun_choices
from .fake_runtime import example_args
from .label import question


def goal_values(goal):
    text = re.sub(r'https?://\S+', '', goal)
    values = re.findall(r'["“]([^"”]+)["”]|\b(\d{4}-\d{2}-\d{2})\b|\b(\d+(?:\.\d+)?)\b', text)
    result = [next(v for v in group if v) for group in values]
    result += [number.replace(',', '') for number in re.findall(r'(?<![\w])-?\d[\d,]*(?:\.\d+)?', text)]
    result += re.findall(r"(?<!\w)'([^'\n]+)'(?!\w)", text)
    months = 'January|February|March|April|May|June|July|August|September|October|November|December'
    result += re.findall(r'\b(?:'+months+r')\s+\d{1,2}(?:,?\s+\d{4})?\b', text, re.I)
    result += re.findall(r'\b[A-Z][\w-]*(?:\s+[A-Z][\w-]*)*', text)
    return list(dict.fromkeys(result + noun_choices(text)))[:100]


def encoded_dates(goal, parameter):
    """Translate explicit dates only when the observed wire value establishes encoding."""
    from datetime import datetime, timezone
    if not re.search(r'date|time|since|until|start|end|from|to', parameter['name'], re.I): return []
    values=[]
    for value in goal_values(goal):
        for fmt in ('%Y-%m-%d','%B %d, %Y','%B %d %Y'):
            try:
                date=datetime.strptime(value,fmt).replace(tzinfo=timezone.utc)
            except ValueError: continue
            example=str(parameter.get('example',''))
            if re.fullmatch(r'\d{4}-\d{2}-\d{2}',example): values.append(date.strftime('%Y-%m-%d'))
            elif re.fullmatch(r'\d{8}',example) and example.startswith(('19','20')): values.append(date.strftime('%Y%m%d'))
            elif re.fullmatch(r'\d{10}',example): values.append(str(int(date.timestamp())))
            elif re.fullmatch(r'\d{13}',example): values.append(str(int(date.timestamp()*1000)))
            break
    return list(dict.fromkeys(values))


def coerce(value, typ):
    if typ == 'str': return str(value)
    if typ == 'int': return int(value)
    if typ == 'float': return float(value)
    if typ == 'bool' and str(value).lower() in ('true', 'false'): return str(value).lower() == 'true'
    raise ValueError('unsupported argument type')


def argument_questions(endpoints, goal):
    questions, bindings = [], {}
    values = goal_values(goal)
    for e in endpoints:
        if not e.get('generated'): continue
        for i, p in enumerate(e['params']):
            # Tokens and pagination controls retain their observed values.
            if p.get('semantics') in ('token', 'page', 'size'): continue
            options = {}
            # Encoded filters/sorts must choose observed wire values as well as goal text.
            observed = [p.get('example')]
            for request in e.get('examples', []):
                observed += parse_qs(urlsplit(request['url']).query).get(p['name'], [])
            parameter_values = encoded_dates(goal, p) + values
            if p.get('semantics') == 'sort':
                parameter_values = re.findall(r'\b(?:most helpful|most recent|lowest price|highest price|highest rated|best selling|newest|oldest|latest|relevance|popular)\b', goal, re.I)
            encoded = []
            example = str(p.get('example', ''))
            if p.get('semantics') in ('sort', 'filter') and p['type'] == 'str':
                # Preserve an observed enum's spelling convention; the grader still
                # verifies that the server applied the requested constraint.
                if re.fullmatch(r'[A-Z]+(?:_[A-Z]+)*', example):
                    encoded = [re.sub(r'[^A-Za-z0-9]+', '_', v).strip('_').upper() for v in parameter_values]
                elif re.fullmatch(r'[a-z]+(?:-[a-z]+)+', example):
                    encoded = [re.sub(r'[^A-Za-z0-9]+', '-', v).strip('-').lower() for v in parameter_values]
                elif re.fullmatch(r'[a-z]+(?:_[a-z]+)+', example):
                    encoded = [re.sub(r'[^A-Za-z0-9]+', '_', v).strip('_').lower() for v in parameter_values]
            for value in observed + (encoded or parameter_values):
                try: typed = coerce(value, p['type'])
                except (ValueError, TypeError): continue
                options[json.dumps(typed)] = typed
            if not options: continue
            name = e['id'] + '_arg_' + str(i)
            questions.append(question(name, 'Choose the exact goal value for this parameter, or KEEP when the goal does not specify it. Use observed wire codes when they mean the requested filter/sort (e.g. cat=apa means apartments). Do not replace opaque category IDs or enums with English phrases. Map every goal constraint to its labelled filter: price under X is an upper bound, between X and Y uses both bounds, condition must use its observed code, location must match the named place, and dates must preserve the observed encoding. Set sort separately from rating or condition.  Never use a different entity, place, number or date. Function: '+e['function']+'; parameter: '+json.dumps(p)+'; observed actions: '+json.dumps(e.get('triggered_by',[]))[:1600], ['KEEP']+list(options)))
            bindings[name] = (e['id'], i, options)
    return questions[:400], {q['name']: bindings[q['name']] for q in questions[:400]}


def argument_candidates(endpoints, bindings, answers):
    variants = {}
    lookup = {e['id']: e for e in endpoints}
    for name, (eid, index, options) in bindings.items():
        choice = answers.get(name, {}).get('choice')
        if choice not in options: continue
        if eid not in variants:
            try: variants[eid] = example_args(lookup[eid])
            except (ValueError, TypeError): continue
        variants[eid][index] = options[choice]
    return [dict(endpoint=eid, function=lookup[eid]['function'], args=args, source='goal arguments') for eid, args in variants.items()]


def detail_candidates(listing, endpoints, limit=4, goal=""):
    """Only bind identifiers present in fresh listing rows, never stored answer rows."""
    values = []
    terms = set(re.findall(r'[a-z0-9]+', re.sub(r'https?://\S+', '', goal).lower()))
    terms -= set('go to and the find show browse what is are of for with price rating hours rules cancellation detail'.split())
    def walk(value, score=0):
        if isinstance(value, dict):
            identity = ' '.join(str(v) for k,v in value.items() if isinstance(v,(str,int)) and re.search(r'name|title|label|text|url|href', k, re.I))
            score = max(score, len(terms & set(re.findall(r'[a-z0-9]+',identity.lower()))))
            for key, item in value.items():
                if isinstance(item, (str, int)) and (key in ('href', 'url', 'id') or key.endswith('_id') or key.endswith('Id')):
                    values.append((score + (1 if key in ("href", "url") else 0), key, item))
                else: walk(item, score)
        elif isinstance(value, list):
            for item in value: walk(item, score)
    walk(listing['rows'])
    result, seen = [], set()
    for _, key, value in sorted(values, key=lambda v: -v[0]):
        for e in endpoints:
            if not e.get('generated') or e.get('semantics') != 'detail': continue
            try: args = example_args(e)
            except (ValueError, TypeError): continue
            matched = False
            if key in ('href', 'url'):
                url = urlsplit(str(value))
                if url.scheme and url.scheme not in ('http', 'https'): continue
                if url.netloc and url.netloc != urlsplit(e['origin']).netloc: continue
                path = e['template'].split('?')[0]
                names = re.findall(r'\{([^}]+)\}', path)
                pattern = re.escape(path)
                pattern = re.sub(r'\\\{[^}]+\\\}', '([^/]+)', pattern)
                match = re.fullmatch(pattern, url.path)
                if not match: continue
                bindings = dict(zip(names, match.groups()))
                query = parse_qs(url.query, keep_blank_values=True)
                valid = True
                for i, p in enumerate(e['params']):
                    param_value = None
                    if p['location'] == 'path' and p['name'] in bindings:
                        param_value = unquote(bindings[p['name']])
                    elif p['location'] == 'query' and p['name'] in query and len(query[p['name']]) == 1:
                        param_value = query[p['name']][0]
                    if param_value is not None:
                        try: args[i] = coerce(param_value, p['type'])
                        except (ValueError, TypeError): valid = False; break
                        matched = True
                matched = (matched or not names) and valid
            else:
                slots = [(i,p) for i,p in enumerate(e['params']) if p.get('semantics') == 'id' and (key == 'id' or key in (p['name'], p.get('python_name')))]
                if len(slots) == 1:
                    i,p = slots[0]
                    try: args[i] = coerce(value, p['type']); matched = True
                    except (ValueError, TypeError): pass
            token = json.dumps([e['id'], args], sort_keys=True)
            if matched and token not in seen:
                seen.add(token)
                result.append(dict(endpoint=e['id'], function=e['function'], args=args, source='live listing/detail'))
                if len(result) >= limit: return result
    return result
