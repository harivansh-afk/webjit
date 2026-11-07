(() => {
  if (window.__webjitQuiet) return;
  const q = window.__webjitQuiet = {pending: 0, mutations: 0, requests: 0, workMs: 0, version: 0, certified: -1, listeners: new Set()};
  // Streaming DOM digest: no full outerHTML or retained document strings per
  // action. A ceiling fails before dispatch instead of comparing an excerpt.
  q.domDigest = () => {
    let a = 2166136261, b = 5381, chars = 0, nodes = 0;
    const add = value => {
      const text = String(value ?? '');
      if ((chars += text.length) > 8 * 1024 * 1024) throw Error('incomplete action evidence: DOM text budget; choose a smaller page');
      for (let i=0; i<text.length; i++) { const c=text.charCodeAt(i); a=Math.imul(a^c,16777619); b=Math.imul(b,33)^c; }
      a=Math.imul(a^0,16777619); b=Math.imul(b,33);
    };
    const scan = (node,depth) => {
      if (++nodes > 250000 || depth > 96) throw Error('incomplete action evidence: DOM depth/node budget; choose a smaller page');
      add(node.nodeType); add(node.nodeName);
      if (node.nodeType === 3 || node.nodeType === 8) add(node.nodeValue);
      if (node.attributes) for (const attr of node.attributes) { add(attr.name); add(attr.value); }
      for (let child=node.firstChild; child; child=child.nextSibling) scan(child,depth+1);
      if (node.shadowRoot) scan(node.shadowRoot,depth+1);
      add('/');
    };
    scan(document,0); return [a>>>0,b>>>0,chars,nodes].join(':');
  };
  q.controlState = target => {
    if (!target) return null;
    const value = target.value, checked = target.checked;
    const content = target.isContentEditable ? target.textContent : null;
    if ((typeof value === 'string' && value.length > 65536) || (content && content.length > 65536))
      throw Error('incomplete action evidence: target value exceeds 64 KiB; choose a smaller field');
    return JSON.stringify([value,checked,content]);
  };
  // All instrumentation waits use originals, so they cannot wait on themselves.
  q.timer = setTimeout.bind(window); q.cancelTimer = clearTimeout.bind(window);
  q.frame = requestAnimationFrame.bind(window); q.cancelFrame = cancelAnimationFrame.bind(window);
  q.idleCallback = window.requestIdleCallback && requestIdleCallback.bind(window);
  const nativeChannel = MessageChannel;
  const microtask = queueMicrotask.bind(window);
  // Keep the renderer scheduling frames across headless/background navigation.
  // This is native infrastructure, not application work: it cannot hold its
  // own readiness fence. In particular, app rAF/idle callbacks must get a turn.
  const pump = () => q.frame(pump);
  q.frame(pump);
  const touch = q.touch = () => { q.version++; for (const f of Array.from(q.listeners)) f(); };
  addEventListener('scroll', touch, true);
  addEventListener('resize', touch);
  const observed = new WeakSet();
  q.observe = root => {
    if (observed.has(root)) return;
    observed.add(root);
    const child = root.defaultView && root.defaultView.__webjitQuiet;
    if (child && child !== q) child.listeners.add(touch);
    new MutationObserver(records => { q.mutations += records.length; touch(); }).observe(root, {subtree: true, childList: true, attributes: true, characterData: true});
  };
  q.observe(document);
  q.busy = (root = document, depth = 0) => {
    if (depth >= 96) return true;
    const visible = n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) &&
      !n.closest('[aria-hidden="true"],[inert]') && Array.from(n.getClientRects()).some(r => r.width > 0 && r.height > 0);
    // "placeholder" also names permanent header spacing and decorative icons.
    // Loading text, semantic busy flags, skeletons and empty collections remain guards.
    const indicators = '[aria-busy="true"],[role="progressbar"]:not([aria-valuenow]),#loading,[class*="skeleton" i],[class*="spinner" i]';
    if (Array.from(root.querySelectorAll(indicators)).some(n => visible(n) && !n.matches('input,textarea'))) return true;
    // Literal loading/redirect shells also occur without ARIA or CSS conventions.
    if (Array.from(root.querySelectorAll('p,li,div,span,button,article,[role="status"]')).some(n =>
      n.childElementCount === 0 && /^(loading|please wait|redirecting)(?:\s*[.\u2026]*)?$/i.test(n.textContent.trim()) && visible(n))) return true;
    // A positive result header paired with an empty collection is not content.
    for (const header of root.querySelectorAll('p,h1,h2,h3,h4,[role="status"],[aria-live]')) {
      if (!/\b[1-9][\d,]*\s+(?:results?|products?|items?|records?)\b/i.test(header.textContent) || !visible(header)) continue;
      const scope = header.closest('main,section,article,[role="region"]') || root;
      const lists = Array.from(scope.querySelectorAll('ul,ol,[role="list"],[role="grid"],tbody')).filter(n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !n.closest('[aria-hidden="true"],[inert]'));
      if (lists.length && lists.every(n => !n.querySelector('li,[role="listitem"],[role="row"],tr'))) return true;
    }
    for (const host of root.querySelectorAll('*')) {
      if (host.shadowRoot && visible(host)) { q.observe(host.shadowRoot); if(q.busy(host.shadowRoot,depth+1)) return true; }
      if (host.tagName === 'IFRAME' && visible(host)) {
        try {
          const doc = host.contentDocument;
          if (doc) { q.observe(doc); if (doc.defaultView.__webjitQuiet) doc.defaultView.__webjitQuiet.checkpoint(); if(doc.readyState !== 'complete' || (doc.defaultView.__webjitQuiet && !doc.defaultView.__webjitQuiet.ready()) || q.busy(doc,depth+1)) return true; }
        } catch (_) { /* Cross-origin frames are marked incomplete by lift. */ }
      }
    }
    return false;
  };
  const start = () => { q.pending++; q.requests++; touch(); };
  const end = () => { q.pending--; touch(); };
  const f = window.fetch;
  window.fetch = function(...a) { start(); try { return f.apply(this, a).finally(end); } catch (e) { end(); throw e; } };
  const send = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function(...a) {
    start(); let done = false; const fin = () => { if (!done) { done = true; end(); } };
    this.addEventListener('loadend', fin, {once: true});
    try { return send.apply(this, a); } catch (e) { fin(); throw e; }
  };
  // Track one-shot work, including chained hydration timers, idle work and
  // React's MessageChannel scheduler. Completion runs after callback microtasks.
  const begin = () => { q.pending++; touch(); };
  const complete = () => microtask(() => { q.pending--; touch(); });
  const instrument = (schedule, cancel, name, cancelName) => {
    const work = new Set();
    window[name] = function(callback, ...args) {
      begin(); let id;
      try {
        id = schedule(function(...values) {
          if (!work.delete(id)) return;
          try { typeof callback === 'function' ? callback.apply(this, values) : (0, eval)(String(callback)); }
          finally { complete(); }
        }, ...args);
        work.add(id); return id;
      } catch (error) { complete(); throw error; }
    };
    window[cancelName] = function(id) {
      if (work.delete(id)) complete();
      return cancel(id);
    };
  };
  instrument(q.timer, q.cancelTimer, 'setTimeout', 'clearTimeout');
  // Timer IDs share a pool: either cancellation API can cancel a timeout.
  window.clearInterval = window.clearTimeout;
  instrument(q.frame, q.cancelFrame, 'requestAnimationFrame', 'cancelAnimationFrame');
  if (q.idleCallback) instrument(q.idleCallback, cancelIdleCallback.bind(window), 'requestIdleCallback', 'cancelIdleCallback');
  window.MessageChannel = function() {
    const channel = new nativeChannel();
    for (const [source, destination] of [[channel.port1, channel.port2], [channel.port2, channel.port1]]) {
      const post = source.postMessage.bind(source);
      let pending = 0;
      source.postMessage = function(...args) {
        begin(); pending++;
        try { return post(...args); } catch (error) { pending--; complete(); throw error; }
      };
      destination.addEventListener('message', () => { if (pending) { pending--; complete(); } });
    }
    return channel;
  };
  window.MessageChannel.prototype = nativeChannel.prototype;
  // Read certificates already include the busy scan. Repeating an O(DOM)
  // scan at every stamp can itself starve the idle callback on huge documents.
  q.scanBusy = () => {
    const start = performance.now();
    try { return q.busy(); } finally { q.workMs += performance.now() - start; }
  };
  q.frameworkBusy = () => {
    if (window.__NUXT__ && window.__NUXT__.isHydrating === true) return true;
    const nuxt = window.$nuxt;
    if (nuxt && (nuxt.isHydrating === true || nuxt.$loading && nuxt.$loading.show === true)) return true;
    if (document.querySelector('[data-hydrating="true"],[data-hydrated="false"],[data-server-rendered="true"]')) return true;
    const roots = [document, document.documentElement, document.body, document.getElementById('__next'), ...document.querySelectorAll('#root,#app,#__nuxt,[data-v-app],[data-reactroot]')].filter(Boolean);
    let react = false;
    for (const node of roots) {
      for (const key of Object.keys(node)) {
        if (!key.startsWith('__reactContainer$')) continue;
        react = true;
        const fiber = node[key], root = fiber && fiber.stateNode;
        if (root && (root.pendingLanes || root.callbackNode || root.isDehydrated || root.current && root.current.memoizedState && root.current.memoizedState.isDehydrated)) return true;
      }
      const app = node.__vue_app__;
      if (app) {
        const instance = app._instance;
        if (instance && (!instance.isMounted || instance.asyncDep && !instance.asyncResolved || instance.subTree && instance.subTree.suspense && instance.subTree.suspense.pendingBranch)) return true;
        const nuxt = app.config && app.config.globalProperties && app.config.globalProperties.$nuxt;
        if (nuxt && nuxt.isHydrating) return true;
      }
    }
    // Next's server data is not a hydration-completed marker.
    return !!(window.__NEXT_DATA__ || window.__next_f) && !react;
  };
  let checkpoint = false;
  q.checkpoint = () => {
    if (checkpoint || q.pending || document.readyState !== 'complete') return;
    checkpoint = true;
    const version = q.version;
    const certify = () => microtask(() => {
      checkpoint = false;
      if (q.version === version && !q.pending && !q.frameworkBusy() && !q.scanBusy()) q.certified = version;
      for (const f of Array.from(q.listeners)) f();
    });
    // An idle checkpoint follows tasks, microtasks, layout and framework work.
    // There is deliberately no timeout option: a starved idle callback cannot
    // certify a renderer. The outer budget returns incomplete instead.
    if (q.idleCallback) q.idleCallback(certify);
    else { const c = new nativeChannel(); c.port1.onmessage = () => { c.port1.close(); c.port2.close(); certify(); }; c.port2.postMessage(null); }
  };
  q.ready = () => document.readyState === 'complete' && !q.pending && q.certified === q.version && !q.frameworkBusy();
  q.stamp = () => q.ready() ? [performance.timeOrigin, q.version] : null;
  addEventListener('DOMContentLoaded', touch); addEventListener('load', touch);
  try { new PerformanceObserver(list => { for (const entry of list.getEntries()) q.workMs += entry.duration; }).observe({type: 'longtask', buffered: true}); } catch (_) {}
})();
