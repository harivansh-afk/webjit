import re, json, math


_strict_json_loads = json.loads


def _lenient_json_loads(s, **kwargs):
    if isinstance(s, (dict, list)):
        return s
    return _strict_json_loads(s, **kwargs)


class _LenientJson:
    def __init__(self):
        self.loads = _lenient_json_loads
        self.dumps = json.dumps
        self.load = json.load
        self.dump = json.dump
        self.JSONDecodeError = json.JSONDecodeError


_webjit_json = _LenientJson()
json = _webjit_json


def _cell_value(value):
    if isinstance(value, dict):
        typed = value.get('typed')
        if typed is not None:
            return typed['value']
        if 'raw' in value:
            return value['raw']
    return value


def sort_by(rows, key):
    # Missing values sort last; a mixed-type column is an error, not a guessed order.
    return sorted(rows, key=lambda row: (_cell_value(row.get(key)) is None, _cell_value(row.get(key))))


def _ordered_values(rows, key):
    if any(isinstance(row.get(key), dict) and 'typed' in row[key] and row[key]['typed'] is None and row[key].get('raw') is not None for row in rows):
        raise ValueError('untyped values for ' + key + '; inspect raw values or use parse_date')
    return [row for row in rows if _cell_value(row.get(key)) is not None]


def latest(rows, key):
    values = _ordered_values(rows, key)
    if not values:
        raise ValueError('latest: no values for ' + key)
    return sort_by(values, key)[-1]


def earliest(rows, key):
    values = _ordered_values(rows, key)
    if not values:
        raise ValueError('earliest: no values for ' + key)
    return sort_by(values, key)[0]


def where(rows, **eq):
    return [row for row in rows if all(k in row and (_cell_value(row[k]) == v or (isinstance(row[k], dict) and row[k].get('raw') == v)) for k, v in eq.items())]


def pick(rows, *fields):
    return [{field: row[field] for field in fields} for row in rows]


def parse_date(s, locale='en-US'):
    s = re.sub(r'(\d)(st|nd|rd|th)\b', r'\1', s.strip(), flags=re.I)
    s = re.sub(r'^(Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday|Mon|Tue|Wed|Thu|Fri|Sat|Sun),?\s+', '', s, flags=re.I)
    s = s.replace(',', '')
    year = month = day = 0
    match = re.fullmatch(r'(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})', s)
    if match:
        year, month, day = [int(v) for v in match.groups()]
    else:
        months = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec']
        match = re.fullmatch(r'([A-Za-z]+)\s+(\d{1,2})\s+(\d{4})', s)
        reverse = re.fullmatch(r'(\d{1,2})[ -]([A-Za-z]+)[ -](\d{4})', s)
        if match or reverse:
            parts = match.groups() if match else reverse.groups()
            mon = parts[0] if match else parts[1]
            if mon[:3].lower() not in months:
                return None
            month = months.index(mon[:3].lower()) + 1
            day = int(parts[1] if match else parts[0])
            year = int(parts[2])
        else:
            match = re.fullmatch(r'(\d{1,2})[./-](\d{1,2})[./-](\d{2}|\d{4})', s)
            if not match:
                return None
            a, b, year = [int(v) for v in match.groups()]
            month, day = (a, b) if locale.lower() in ['en-us', 'en'] and '.' not in s else (b, a)
            if year < 100:
                year += 2000 if year < 70 else 1900
    leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
    days = [31, 29 if leap else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    if year < 1 or month < 1 or month > 12 or day < 1 or day > days[month - 1]:
        return None
    return f'{year:04d}-{month:02d}-{day:02d}'


def _parse_number(s, locale):
    s = s.strip().replace('−', '-')
    if not re.fullmatch(r'[+-]?(?:\d[\d., \u00a0\u202f\x27]*|[.,]\d+)', s):
        return None
    comma = locale.lower().split('-')[0].split('_')[0] in ['de', 'fr', 'es', 'it', 'pt', 'nl', 'da', 'fi', 'sv', 'no', 'pl', 'ru', 'tr']
    decimal = (',' if s.rfind(',') > s.rfind('.') else '.') if ',' in s and '.' in s else (',' if comma else '.')
    grouping = '.' if decimal == ',' else ','
    parts = s.lstrip('+-').split(decimal)
    if len(parts) > 2 or (len(parts) == 2 and (not parts[1] or not parts[1].isdigit())):
        return None
    groups = re.split('[' + re.escape(grouping) + " \u00a0\u202f']", parts[0])
    if len(groups) > 1:
        western = bool(groups[0]) and len(groups[0]) <= 3 and all(len(g) == 3 for g in groups[1:])
        indian = locale.lower().endswith('-in') and bool(groups[0]) and len(groups[0]) <= 2 and len(groups[-1]) == 3 and all(len(g) == 2 for g in groups[1:-1])
        if not western and not indian:
            return None
    for sep in [grouping, ' ', '\u00a0', '\u202f', "'"]:
        s = s.replace(sep, '')
    return float(s.replace(decimal, '.'))


def parse_money(s, locale='en-US'):
    s = s.strip()
    negative = s.startswith('(') and s.endswith(')')
    if negative:
        s = s[1:-1]
    negative = negative or s.startswith('-')
    s = s.lstrip('+-')
    currencies = [('US$', 'USD'), ('CA$', 'CAD'), ('C$', 'CAD'), ('AU$', 'AUD'), ('A$', 'AUD'), ('USD', 'USD'), ('EUR', 'EUR'), ('GBP', 'GBP'), ('JPY', 'JPY'), ('INR', 'INR'), ('CAD', 'CAD'), ('AUD', 'AUD'), ('CNY', 'CNY'), ('CHF', 'CHF'), ('QAR', 'QAR'), ('AED', 'AED'), ('€', 'EUR'), ('£', 'GBP'), ('₹', 'INR'), ('¥', None), ('$', None)]
    for symbol, code in currencies:
        if s.startswith(symbol) or s.endswith(symbol):
            amount = _parse_number(s[len(symbol):] if s.startswith(symbol) else s[:-len(symbol)], locale)
            if amount is None:
                return None
            amount = -amount if negative else amount
            return {'kind': 'currency', 'value': amount, 'amount': amount, 'currency': code, 'symbol': symbol}
    return None
