async function(a) {
  let r;
  try {
    r = await fetch(a.url, {method:a.method, body:a.body,
      headers:a.body===null?undefined:{'Content-Type':'application/json'},
      credentials:'include', mode:'cors', redirect:'error'});
  } catch (e) {
    return {_sdk_http:null, error:'SDK fetch error: '+e.message+'; HTTP status/body unavailable (browser network or origin refusal)'};
  }
  const t = await r.text();
  if (!r.ok) return {_sdk_http:r.status, error:'SDK HTTP '+r.status+'; body: '+t.slice(0,200)};
  try { return {_sdk_http:r.status, value:JSON.parse(t)}; } catch (_) {}
  if ((r.headers.get('content-type')||'').includes('text/html') || /^\s*<(?:!doctype|html|head|body|main|div|article)\b/i.test(t))
    return {_sdk_http:r.status, value:t};
  return {_sdk_http:r.status, error:'SDK response is not JSON or HTML; HTTP '+r.status+'; body: '+t.slice(0,200)};
}
