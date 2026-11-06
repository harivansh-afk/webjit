// Read-only DOM census. Samples use UTF-8 byte limits, independently of task terms.
(() => {
  const limit = 65536, enc = new TextEncoder();
  const clip = (s, n = limit) => new TextDecoder().decode(enc.encode(s).slice(0, n), {stream:true});
  const source = () => ({present:false,count:0,bytes:0,sample:'',items:[],errors:[],status:'measured'});
  const out = Object.fromEntries(['hydration','json_ld','microdata_rdfa','meta','feeds','forms','dom'].map(k=>[k,source()]));
  const add = (key, text, detail) => {
    const s=out[key]; s.present=true; s.count++; s.bytes+=enc.encode(text).length;
    s.sample=clip(s.sample+(s.sample?'\n':'')+clip(text,16384));
    if(s.items.length<256) s.items.push(detail);
  };
  const seen = new Set();
  for (const name of ['__NEXT_DATA__','__NUXT__','__INITIAL_STATE__','__APOLLO_STATE__','__RELAY','__RELAY_STORE__','__remixContext','__reactRouterContext', ...Object.keys(window).filter(k=>k.startsWith('__sveltekit')).slice(0,8)]) {
    try {
      const v=window[name];
      if(v!=null && typeof v!=='function') { const text=JSON.stringify(v); if(text) {add('hydration',text,{kind:'global',name,bytes:enc.encode(text).length}); seen.add(text);} }
    } catch(e) { out.hydration.errors.push(name+': '+String(e)); }
  }
  for(const el of document.scripts) {
    const text=el.textContent||'', type=(el.type||'').toLowerCase();
    if(type==='application/ld+json') {
      let valid=true; try {JSON.parse(text);}catch {valid=false;}
      add('json_ld',text,{valid_json:valid,bytes:enc.encode(text).length}); continue;
    }
    const marker = /(?:__NEXT_DATA__|__next_f\.push|__NUXT__|__NUXT_DATA__|__INITIAL_STATE__|__APOLLO_STATE__|__RELAY|__remixContext|__reactRouterContext|__sveltekit|data-sveltekit)/.test(text+' '+el.id+' '+el.outerHTML.slice(0,300));
    if(!el.src && (type==='application/json'||marker||el.hasAttribute('data-sveltekit-fetched'))) {
      if(seen.has(text)) continue; seen.add(text);
      let valid=true; try {JSON.parse(text);}catch {valid=false;}
      add('hydration',text,{kind:type==='application/json'?'inline_json':'bootstrap_script',id:el.id,valid_json:valid,bytes:enc.encode(text).length});
    }
  }
  for(const el of document.querySelectorAll('astro-island[props]')) add('hydration',el.getAttribute('props'),{kind:'astro_props'});
  for(const el of document.querySelectorAll('[itemscope],[typeof]')) {
    const props=Array.from(el.querySelectorAll('[itemprop],[property]')).slice(0,100).map(p=>({name:p.getAttribute('itemprop')||p.getAttribute('property'),value:p.getAttribute('content')||p.getAttribute('href')||p.getAttribute('src')||p.textContent.trim()}));
    const item={type:el.getAttribute('itemtype')||el.getAttribute('typeof'),properties:props};
    add('microdata_rdfa',JSON.stringify(item),item);
  }
  // Include standalone RDFa properties with no typed ancestor too.
  for(const el of document.querySelectorAll('[property]')) if(el.tagName!=='META'&&!el.closest('[typeof],[itemscope]')) {
    const item={name:el.getAttribute('property'),value:el.getAttribute('content')||el.getAttribute('href')||el.textContent.trim()};
    add('microdata_rdfa',JSON.stringify(item),item);
  }
  for(const el of document.querySelectorAll('meta[name][content],meta[property][content]')) {
    const item={name:el.name||el.getAttribute('property'),content:el.content}; add('meta',JSON.stringify(item),item);
  }
  for(const el of document.querySelectorAll('link[href]')) if(/(?:rss|atom)/i.test(el.type)) {
    const item={type:el.type,title:el.title,url:el.href}; add('feeds',JSON.stringify(item),item);
  }
  for(const el of document.forms) {
    const item={method:el.method.toUpperCase(),action:el.action,fields:Array.from(el.elements).map(f=>({name:f.name||'',type:f.type||f.tagName.toLowerCase(),label:(f.labels?Array.from(f.labels).map(l=>l.innerText).join(' '):'')||f.getAttribute('aria-label')||f.placeholder||''}))};
    add('forms',JSON.stringify(item),item);
  }
  const text=document.body?.innerText||'';
  out.dom={...source(),present:!!text,count:text?1:0,bytes:enc.encode(text).length,sample:clip(text)};
  return {url:location.href,title:document.title,ready_state:document.readyState,sources:out,script_urls:Array.from(document.scripts).filter(s=>s.src).map(s=>s.src),well_known_links:Array.from(document.querySelectorAll('[href]')).map(e=>e.href).filter(u=>typeof u==='string'&&u.includes('/.well-known/')).slice(0,4),challenge_hint:/just a moment|verify you are human|access denied|captcha|checking your browser|pardon our interruption|robot or human/i.test(document.title+' '+text.slice(0,1500))};
})()
