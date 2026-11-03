const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const run=eval('('+fs.readFileSync(__dirname+'/../src/sdk_fetch.js','utf8')+')');
const args={url:'https://example.com/api',method:'GET',body:null};
test('HTTP failure includes status and exactly bounded body',async()=>{
 global.fetch=async()=>new Response('x'.repeat(500),{status:403});
 const r=await run(args); assert.equal(r._sdk_http,403);assert.equal(r.error,'SDK HTTP 403; body: '+'x'.repeat(200));
});
test('JSON and HTML succeed, other response bodies fail with status',async()=>{
 global.fetch=async()=>new Response('{"items":[]}',{status:200});assert.deepEqual((await run(args)).value,{items:[]});
 global.fetch=async()=>new Response('<html>ok</html>',{headers:{'Content-Type':'text/html'}});assert.equal((await run(args)).value,'<html>ok</html>');
 global.fetch=async()=>new Response('not a structured response');assert.match((await run(args)).error,/not JSON or HTML; HTTP 200; body:/);
});
test('browser refusal reports status and body as unavailable',async()=>{
 global.fetch=async()=>{throw new TypeError('Failed to fetch')};const r=await run(args);assert.equal(r._sdk_http,null);assert.match(r.error,/origin refusal/);
});
