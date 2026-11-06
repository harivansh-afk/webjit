function(source) {
  const items = [];
  let total = 0, incomplete = false, nodes = 0, stringBytes = 0;
  const encoder = new TextEncoder();
  // Clone data descriptors only: no toJSON/getters, cycles or program evaluation.
  function clone(value, seen = new Set(), depth = 0) {
    if (++nodes > 50000 || depth > 24) throw Error('bounds');
    if (typeof value === 'string') {
      if (value.length > 1048576) throw Error('bounds');
      stringBytes += encoder.encode(value).length;
      if (stringBytes > 1048576) throw Error('bounds');
      return value;
    }
    if (value === null || ['boolean','number'].includes(typeof value)) return value;
    if (typeof value !== 'object') return null;
    if (seen.has(value)) throw Error('cycle');
    seen.add(value);
    const out = Array.isArray(value) ? [] : Object.create(null);
    const keys = Object.keys(value);
    for (const key of keys) {
      if (key.length > 1048576) throw Error('bounds');
      stringBytes += encoder.encode(key).length;
      if (stringBytes > 1048576) throw Error('bounds');
    }
    if (keys.length > 10000) throw Error('bounds');
    for (const key of keys) {
      const d = Object.getOwnPropertyDescriptor(value, key);
      if (d && 'value' in d) out[key] = clone(d.value, seen, depth + 1);
    }
    seen.delete(value);
    return out;
  }
  function add(path, platform, value) {
    try {
      nodes = 0; stringBytes = 0;
      const clean = clone(value);
      const bytes = encoder.encode(JSON.stringify(clean)).length;
      if (items.length >= 64 || total + bytes > 1048576) throw Error('bounds');
      if (clean && typeof clean === 'object') { items.push({path, platform, value:clean}); total += bytes; }
    } catch (_) { incomplete = true; }
  }
  function parse(path, platform, text) {
    if (text.length > 1048576) { incomplete = true; return; }
    try { add(path, platform, JSON.parse(text)); } catch (_) { incomplete = true; }
  }
  if (source === 'hydration') {
    const globals = {
      __NEXT_DATA__: 'next', __NUXT__: 'nuxt', __INITIAL_STATE__: 'unknown',
      __APOLLO_STATE__: 'apollo', __PRELOADED_STATE__: 'redux',
      __RELAY__: 'relay', __RELAY_STORE__: 'relay', __RELAY: 'relay',
      __remixContext: 'remix', __reactRouterContext: 'remix'
    };
    for (const [key, platform] of Object.entries(globals)) {
      const d = Object.getOwnPropertyDescriptor(window, key);
      if (d && 'value' in d && d.value) add(key, platform, d.value);
    }
    for (const key of Object.keys(window).filter(k => k.startsWith('__sveltekit_')).slice(0,16)) {
      const d = Object.getOwnPropertyDescriptor(window, key);
      if (d && 'value' in d) add(key, 'sveltekit', d.value);
    }
    for (const [i, el] of [...document.querySelectorAll('script[type="application/json"]')].slice(0,65).entries()) {
      let platform = el.id === '__NEXT_DATA__' ? 'next' : el.id === '__NUXT_DATA__' ? 'nuxt' : el.hasAttribute('data-sveltekit-fetched') ? 'sveltekit' : 'unknown';
      parse(`script/${el.id || i}`, platform, el.textContent);
    }
    // Astro props are data tuples, not JavaScript; decode without evaluating code.
    function astro(value) {
      if (!Array.isArray(value) || value.length !== 2) return value;
      const [type, data] = value;
      if (type === 0 && data && typeof data === 'object') return Object.fromEntries(Object.entries(data).map(([k,v]) => [k,astro(v)]));
      if (type === 1 && Array.isArray(data)) return data.map(astro);
      if (type === 0) return data;
      if (type === 3 || type === 6 || type === 9) return data;
      throw Error('unsupported Astro encoding');
    }
    for (const [i, el] of [...document.querySelectorAll('astro-island[props]')].slice(0,65).entries()) {
      try {
        const text = el.getAttribute('props');
        if (text.length > 1048576) throw Error('bounds');
        const data = JSON.parse(text);
        add(`astro/${i}`, 'astro', Object.fromEntries(Object.entries(data).map(([k,v]) => [k,astro(v)])));
      } catch (_) { incomplete = true; }
    }
  } else {
    for (const [i, el] of [...document.querySelectorAll('script[type="application/ld+json"]')].slice(0,65).entries()) parse(`jsonld/${i}`, 'schema.org', el.textContent);
    for (const [i, el] of [...document.querySelectorAll('[itemscope][itemtype]')].slice(0,65).entries()) {
      const row = {'@type':el.getAttribute('itemtype').split(/\s+/).filter(Boolean)};
      if (el.hasAttribute('itemid')) row['@id'] = el.getAttribute('itemid');
      for (const prop of [...el.querySelectorAll('[itemprop]')].slice(0,100)) {
        if (prop.parentElement.closest('[itemscope]') !== el) continue;
        if (prop.textContent.length > 1048576) { incomplete = true; continue; }
        const value = prop.getAttribute('content') ?? prop.getAttribute('href') ?? prop.getAttribute('src') ?? prop.getAttribute('datetime') ?? prop.textContent;
        for (const name of prop.getAttribute('itemprop').split(/\s+/)) {
          if (!name || ['__proto__','constructor','prototype'].includes(name)) continue;
          row[name] = row[name] === undefined ? value : [].concat(row[name],value);
        }
      }
      add(`microdata/${i}`, 'schema.org', row);
    }
  }
  return {url:location.href, items, incomplete};
}
