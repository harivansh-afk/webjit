(() => {
  if (window.__webjitQuiet) {
    // A tab instrumented by an older CLI keeps its hook until navigation.
    // Let the new action boundary leave that document without a TypeError.
    window.__webjitQuiet.restart ||= window.__webjitQuiet.touch;
    return;
  }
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
  q.lastChange = performance.now();
  const notify = () => { for (const f of Array.from(q.listeners)) f(); };
  const touch = q.touch = () => { q.lastChange = performance.now(); q.version++; notify(); };
  // Admit startup/action data work for a bounded window, not until the network
  // goes silent. A poll may return headers and then stream forever. Its eventual
  // DOM writes still invalidate the certificate after it leaves this cohort.
  const requestWindowMs = 500;
  q.requestUntil = performance.now() + requestWindowMs;
  q.restart = () => { q.requestUntil = performance.now() + requestWindowMs; touch(); };
  addEventListener('scroll', touch, true);
  addEventListener('resize', touch);
  const observed = new WeakSet();
  const contains = (scope, node) => {
    while (node) {
      if (scope.contains(node)) return true;
      node = node.getRootNode().host;
    }
    return false;
  };
  q.observe = root => {
    if (observed.has(root)) return;
    observed.add(root);
    const child = root.defaultView && root.defaultView.__webjitQuiet;
    if (child && child !== q) child.listeners.add(touch);
    new MutationObserver(records => {
      q.mutations += records.length;
      // Scope explicit reads to their subtree; replacements of that subtree
      // also invalidate it. Unrelated clocks/banners cannot starve the read.
      if (!q.scope || !q.scope.isConnected || records.some(r => contains(q.scope, r.target) ||
          r.type === 'attributes' && contains(r.target, q.scope) ||
          r.type === 'childList' && Array.from(r.removedNodes).some(n => n.contains(q.scope)))) touch();
    }).observe(root, {subtree: true, childList: true, attributes: true, characterData: true});
  };
  q.observe(document);
  q.setScope = node => { if (q.scope !== node) { q.scope = node; touch(); } };
  const indicatorsSeen = new WeakMap();
  const loading = n => {
    const signature = n.outerHTML;
    const old = indicatorsSeen.get(n);
    if (!old || old.signature !== signature) indicatorsSeen.set(n, {signature, since: performance.now()});
    return performance.now() - indicatorsSeen.get(n).since < 2000;
  };
  q.busy = (root = document, depth = 0) => {
    if (depth >= 96) return "depth-limit";
    const select = selector => [...(root.matches && root.matches(selector) ? [root] : []), ...root.querySelectorAll(selector)];
    const visible = n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) &&
      !n.closest('[aria-hidden="true"],[inert]') && Array.from(n.getClientRects()).some(r => r.width > 0 && r.height > 0);
    // "placeholder" also names permanent header spacing and decorative icons.
    // Loading text, semantic busy flags, skeletons and empty collections remain guards.
    const indicators = '[aria-busy="true"],[role="progressbar"]:not([aria-valuenow]),#loading,[class*="skeleton" i],[class*="spinner" i]';
    for (const n of select(indicators)) {
      if (!visible(n)) { indicatorsSeen.delete(n); continue; }
      if (visible(n) && !n.matches('input,textarea') && (n.getAttribute('aria-busy') === 'true' || loading(n))) return 'indicator:' + n.tagName + '#' + n.id + '.' + n.className;
    }
    // Literal loading/redirect shells also occur without ARIA or CSS conventions.
    if (select('p,li,div,span,button,article,main,section,[role="status"]').some(n =>
      n.childElementCount === 0 && /^(loading|please wait|redirecting)(?:\s*[.\u2026]*)?$/i.test(n.textContent.trim()) && visible(n) && loading(n))) return 'loading-text';
    // A positive result header paired with an empty collection is not content.
    for (const header of root.querySelectorAll('p,h1,h2,h3,h4,[role="status"],[aria-live]')) {
      if (!/\b[1-9][\d,]*\s+(?:results?|products?|items?|records?)\b/i.test(header.textContent) || !visible(header)) continue;
      const scope = header.closest('main,section,article,[role="region"]') || root;
      const lists = Array.from(scope.querySelectorAll('ul,ol,[role="list"],[role="grid"],tbody')).filter(n => n.checkVisibility({opacityProperty:true,visibilityProperty:true}) && !n.closest('[aria-hidden="true"],[inert]'));
      if (lists.length && lists.every(n => !n.querySelector('li,[role="listitem"],[role="row"],tr'))) return 'empty-results';
    }
    for (const host of root.querySelectorAll('*')) {
      if (host.shadowRoot && visible(host)) { q.observe(host.shadowRoot); const reason = q.busy(host.shadowRoot, depth+1); if(reason) return reason; }
      if (host.tagName === 'IFRAME' && visible(host)) {
        try {
          const doc = host.contentDocument;
          if (doc) { q.observe(doc); if (doc.defaultView.__webjitQuiet) doc.defaultView.__webjitQuiet.checkpoint(); if(doc.readyState !== 'complete' || (doc.defaultView.__webjitQuiet && !doc.defaultView.__webjitQuiet.ready()) || q.busy(doc, depth+1)) return 'frame'; }
        } catch (_) { /* Cross-origin frames are marked incomplete by lift. */ }
      }
    }
    return false;
  };
  // Admitted data requests are a bounded cohort of navigation/action work, not
  // a network-idle condition. Autonomous post-load fetch/XHR share a shorter
  // tail from load; input and explicit agent scripts keep the whole window
  // for the data work they start.
  const backgroundTailMs = 100;
  let scheduled = 0, strictCallback = 0;
  let loadedAt = document.readyState === 'complete' ? performance.now() : null;
  let loadFinished = loadedAt !== null;
  addEventListener('load', () => {
    loadedAt = performance.now();
    // readyState becomes complete before load handlers run. Drain that dispatch
    // before accepting a certificate or treating new work as background work.
    const channel = new nativeChannel();
    channel.port1.onmessage = () => {
      channel.port1.close(); channel.port2.close(); loadFinished = true; touch();
    };
    channel.port2.postMessage(null);
  }, {once:true});
  q.actionAt = -Infinity;
  q.markAction = () => { q.actionAt = performance.now(); q.restart(); };
  const owned = () => performance.now() <= q.actionAt + requestWindowMs;
  q.inflight = new Map();
  let requestId = 0;
  const start = (url, bodyRead) => {
    q.requests++;
    // Past the admission window a request is never a fence; its eventual DOM
    // writes still invalidate the certificate.
    if (performance.now() > q.requestUntil) return () => {};
    const id = ++requestId;
    q.inflight.set(id, {url: String(url)});
    q.pending++; notify();
    let done = false, timer = null;
    const finish = expired => {
      if (done) return;
      done = true; q.cancelTimer(timer); q.inflight.delete(id); q.pending--;
      // Completion without a DOM effect keeps the certificate. An expired
      // fetch is still open: its headers may be about to start a tracked body
      // read, so the certificate needs a fresh quiet interval. XHR completes
      // atomically at loadend and needs none.
      if (expired && bodyRead) touch(); else notify();
    };
    let expiry = requestWindowMs;
    // Only autonomous post-load requests share the tail. Input, parser,
    // load-handler and scheduled-callback requests keep the whole cohort
    // window. Expiry merely allows an idle checkpoint: busy UI/frameworks
    // still veto it.
    if (!owned() && loadFinished && !scheduled) expiry = Math.min(expiry, Math.max(0, loadedAt + backgroundTailMs - performance.now()));
    timer = q.timer(() => finish(true), expiry);
    return () => finish(false);
  };
  const f = window.fetch;
  window.fetch = function(...a) { const end = start(a[0] && a[0].url || a[0], true); try { return f.apply(this, a).finally(end); } catch (e) { end(); throw e; } };
  const open = XMLHttpRequest.prototype.open, send = XMLHttpRequest.prototype.send;
  const urls = new WeakMap();
  XMLHttpRequest.prototype.open = function(method, url, ...args) {
    const result = open.call(this, method, url, ...args);
    urls.set(this, typeof url === 'string' ? url : 'XMLHttpRequest'); return result;
  };
  XMLHttpRequest.prototype.send = function(...a) {
    const fin = start(urls.get(this) || "XMLHttpRequest");
    this.addEventListener('loadend', fin, {once: true});
    try { return send.apply(this, a); } catch (e) { fin(); throw e; }
  };
  // Track one-shot work, including chained hydration timers, idle work, body
  // reads and React's MessageChannel scheduler. Completion runs after callback
  // microtasks. Pending work gates readiness while it runs, but a callback with
  // no DOM effect must not change the content generation or restart DOM
  // stability: performance observers can schedule callbacks during an AX
  // capture, and treating those as mutations causes an endless re-lift.
  const begin = () => { scheduled++; q.pending++; notify(); };
  const complete = () => microtask(() => { scheduled--; q.pending--; notify(); });
  // fetch resolves at headers. Consuming a response body may finish in a later
  // task; retain that work without cloning or buffering response bytes ourselves.
  for (const name of ['text','json','arrayBuffer','blob','formData','bytes']) {
    const read = Response.prototype[name];
    if (!read) continue;
    Response.prototype[name] = function(...args) {
      begin();
      try { return read.apply(this, args).finally(complete); }
      catch (error) { complete(); throw error; }
    };
  }
  const instrument = (schedule, cancel, name, cancelName) => {
    const work = new Map();
    window[name] = function(callback, ...args) {
      // Preserve main's exclusion of long housekeeping timers.
      if (name === 'setTimeout' && Number(args[0]) >= 2000) return schedule(callback, ...args);
      // Deferred page initialization and its timer chains stay strict, bounded
      // to two seconds each. Only autonomous post-load timeouts may outlive
      // this observation's tail.
      const background = name === 'setTimeout' && loadFinished &&
        !owned() && !strictCallback && !q.frameworkBusy() && !q.scanBusy();
      begin(); let id;
      const entry = {active: true, expiry: null};
      const release = () => { if (entry.active) { entry.active = false; complete(); } };
      try {
        id = schedule(function(...values) {
          if (!work.delete(id)) return;
          q.cancelTimer(entry.expiry);
          // Expiration ends the wait, never cancels application work. A later
          // callback still invalidates the certificate and owns its microtasks.
          if (!entry.active) { entry.active = true; begin(); }
          if (!background) strictCallback++;
          try { typeof callback === 'function' ? callback.apply(this, values) : (0, eval)(String(callback)); }
          finally { if (!background) microtask(() => { strictCallback--; }); release(); }
        }, ...args);
        work.set(id, entry);
        entry.expiry = q.timer(release, background ? Math.max(0, loadedAt + backgroundTailMs - performance.now()) : 2000);
        return id;
      } catch (error) { release(); throw error; }
    };
    window[cancelName] = function(id) {
      const entry = work.get(id);
      if (entry) {
        work.delete(id); q.cancelTimer(entry.expiry);
        if (entry.active) { entry.active = false; complete(); }
      }
      return cancel(id);
    };
  };
  instrument(q.timer, q.cancelTimer, 'setTimeout', 'clearTimeout');
  // Timer IDs share a pool: either cancellation API can cancel a timeout.
  window.clearInterval = window.clearTimeout;
  // Decorative animation loops are not work fences; their DOM writes still
  // invalidate the scoped mutation certificate and its 150 ms quiet interval.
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
    try { return q.busy(q.scope && q.scope.isConnected ? q.scope : document); } finally { q.workMs += performance.now() - start; }
  };
  q.frameworkBusy = () => {
    if (window.__NUXT__ && window.__NUXT__.isHydrating === true) return true;
    const nuxt = window.$nuxt;
    if (nuxt && (nuxt.isHydrating === true || nuxt.$loading && nuxt.$loading.show === true)) return true;
    if (document.querySelector('[data-hydrating="true"],[data-hydrated="false"]')) return true;
    const roots = [document, document.documentElement, document.body, document.getElementById('__next'), ...document.querySelectorAll('#root,#app,#__nuxt,[data-v-app],[data-reactroot]')].filter(Boolean);
    for (const node of roots) {
      for (const key of Object.keys(node)) {
        if (!key.startsWith('__reactContainer$')) continue;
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
    // Server data alone is not evidence of an outstanding client hydration.
    return false;
  };
  q.reason = () => !loadFinished || document.readyState !== 'complete' ? 'document' : q.inflight.size ? 'requests:' + Array.from(q.inflight.values(), r => r.url).join(',') : q.pending ? 'scheduled-work:' + q.pending :
    performance.now() - q.lastChange < 150 ? 'dom-quiescence' : q.frameworkBusy() ? 'hydration' : q.scanBusy();
  let checkpoint = false;
  q.checkpoint = () => {
    if (checkpoint || q.pending || !loadFinished || document.readyState !== 'complete' || q.ready()) return;
    checkpoint = true;
    const quietLeft = 150 - (performance.now() - q.lastChange);
    if (quietLeft > 0) {
      q.timer(() => { checkpoint = false; q.checkpoint(); }, quietLeft);
      return;
    }
    const version = q.version;
    const certify = () => microtask(() => {
      checkpoint = false;
      const ready = q.version === version && !q.pending && !q.frameworkBusy() && !q.scanBusy();
      if (ready) q.certified = version;
      // A persistent busy indicator must not spin native tasks. Work/mutations
      // wake listeners directly; recheck CSS/decorative busy transitions too.
      if (ready || q.version !== version || q.pending) notify();
      else q.timer(notify, 50);
    });
    // Application idle callbacks are tracked above and must finish first.
    // Once no work remains, drain a native task and its microtasks, then check
    // the mutation generation and visible layout. Waiting for an extra native
    // rAF here adds no application evidence and headless Chrome can throttle it
    // to 1 Hz even with focus emulation. Input geometry still waits real frames.
    const channel = new nativeChannel();
    channel.port1.onmessage = () => {
      channel.port1.close(); channel.port2.close(); certify();
    };
    channel.port2.postMessage(null);
  };
  q.ready = () => loadFinished && document.readyState === 'complete' && !q.pending && q.certified === q.version && !q.frameworkBusy();
  q.stamp = () => q.ready() ? [performance.timeOrigin, q.version] : null;
  addEventListener('DOMContentLoaded', q.restart); addEventListener('load', touch);
  // Frame replacement is not a mutation of its owner element.
  addEventListener('load', event => { if (event.target?.matches?.('iframe,frame')) touch(); }, true);
  try { new PerformanceObserver(list => { for (const entry of list.getEntries()) q.workMs += entry.duration; }).observe({type: 'longtask', buffered: true}); } catch (_) {}
})();
