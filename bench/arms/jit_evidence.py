"""Grounded proof values, requirement identity, and observed navigation URLs."""
import dataclasses
import html
import json
import re
from urllib.parse import urljoin, urlsplit


def serial(value):
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return serial(dataclasses.asdict(value))
    if isinstance(value, dict):
        return {str(k): serial(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [serial(v) for v in value]
    if value is None or isinstance(value, (str, int, float, bool)):
        return value
    raise TypeError('non-data proof value')


def nonempty(value):
    if value is None:
        return False
    if isinstance(value, str):
        return bool(value.strip())
    if isinstance(value, (dict, list, tuple)):
        return bool(value) and any(nonempty(v) for v in (value.values() if isinstance(value, dict) else value))
    return True  # zero and False can be meaningful observations


def grounded(proof, observed):
    if type(proof) is type(observed) and proof == observed:
        return True
    if isinstance(proof, str) and isinstance(observed, str) and proof in observed:
        return True
    if isinstance(observed, dict):
        if isinstance(proof, dict) and all(k in observed and grounded(v, observed[k]) for k, v in proof.items()):
            return True
        return any(grounded(proof, v) for v in observed.values())
    if isinstance(observed, list):
        if isinstance(proof, list):
            return all(any(grounded(p, v) for v in observed) for p in proof)
        return any(grounded(proof, v) for v in observed)
    return False


class Evidence:
    def __init__(self, root):
        p = urlsplit(root)
        self.root = p._replace(path='/', query='', fragment='').geturl()
        self.urls = {self.root}
        self.requirements = []
        self.begin()

    def begin(self):
        self.declared = 0
        self.started = False
        self.reads = []
        self.guards = []

    def require(self, label):
        if self.started:
            raise ValueError('require lines must precede all browser/SDK calls')
        if not isinstance(label, str) or not label.strip():
            raise ValueError('require needs a nonempty constraint')
        i = self.declared
        if i < len(self.requirements):
            if self.requirements[i] != label:
                raise ValueError('retain requirement IDs and wording across repairs: ' + json.dumps(self.requirements))
        else:
            self.requirements.append(label)
        self.declared += 1
        return f'r{self.declared}'

    def before_call(self):
        if not self.requirements or self.declared != len(self.requirements):
            raise ValueError('Declare every requirement before acting: ' + json.dumps(self.requirements))
        self.started = True

    def observe_urls(self, value, base):
        if isinstance(value, dict):
            for key, v in value.items():
                if key in ('href', 'url') and isinstance(v, str):
                    absolute = urljoin(base, html.unescape(v))
                    if urlsplit(absolute).scheme in ('http', 'https'):
                        self.urls.add(absolute)
                self.observe_urls(v, base)
        elif isinstance(value, list):
            for v in value:
                self.observe_urls(v, base)
        elif isinstance(value, str):
            for href in re.findall(r'''https?://[^\s<>"'\\]+''', value):
                self.urls.add(html.unescape(href).rstrip('),;'))
            for href in re.findall(r'''href\s*=\s*["']([^"']+)["']''', value):
                self.urls.add(urljoin(base, html.unescape(href)))

    def navigate(self, url, current):
        absolute = urljoin(current, url)
        p = urlsplit(absolute)
        if not p.path and not p.query and not p.fragment:
            absolute = p._replace(path='/').geturl()
        if absolute not in self.urls:
            raise ValueError('Guessed navigation URL rejected; use an href observed in the brief/read: ' + absolute)
        return absolute

    def read(self, name, value, base):
        value = serial(value)
        self.reads.append((name, value))
        self.observe_urls(value, base)

    def guard(self, label):
        self.guards.append(label)
        return f'g{len(self.guards)}'

    def check(self, proved):
        if not self.requirements or self.declared != len(self.requirements):
            raise ValueError('No complete requirements declared; retain all IDs')
        if not isinstance(proved, dict):
            proved = {}
        expected = {f'r{i}' for i in range(1, len(self.requirements) + 1)}
        if set(proved) - expected:
            raise ValueError('proved cites an unknown requirement')
        failures = []
        for i, requirement in enumerate(self.requirements, 1):
            value = serial(proved.get(f'r{i}'))
            guard = isinstance(value, str) and value in {f'g{n}' for n in range(1, len(self.guards) + 1)}
            if not nonempty(value) or not (guard or any(grounded(value, observed) for _, observed in self.reads)):
                failures.append(f'r{i}: {requirement}')
        if failures:
            raise ValueError('Unproven requirements:\n' + '\n'.join(failures) + '\nCite nonempty recorded values or passed gN guards from this program.')
        return serial(proved)
