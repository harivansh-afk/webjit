(() => {
const visible=e=>!!(e.getClientRects().length)&&getComputedStyle(e).visibility!=='hidden';
const text=e=>(e.innerText||e.getAttribute('aria-label')||e.title||'').trim().slice(0,180);
const links=[...document.querySelectorAll('a[href]')].filter(visible).map(e=>({url:e.href,text:text(e),nav:!!e.closest('nav,header,[role=navigation]'),main:!!e.closest('main,[role=main],article'),card:!!e.closest('article,[itemtype],li,[class*=result],[class*=card],[class*=product]'),image:!!e.querySelector('img'),pagination:!!e.closest('[class*=pagin],[aria-label*=agin]')}));
const search=[...document.querySelectorAll('input')].find(e=>visible(e)&&!e.disabled&&(e.type==='search'||e.getAttribute('role')==='searchbox'||/search|query/i.test([e.name,e.placeholder,e.getAttribute('aria-label')].join(' '))));
if(search)search.setAttribute('data-webjit-explore-search','1');
const suggestions=[...document.querySelectorAll('[role=option],datalist option')].map(e=>text(e)||e.value).filter(Boolean).slice(0,15);
const selects=[...document.querySelectorAll('select')].filter(visible).map((e,i)=>{e.setAttribute('data-webjit-explore-select',String(i));return {index:i,name:[e.name,e.id,e.getAttribute('aria-label'),e.labels?.[0]?.innerText].filter(Boolean).join(' '),options:[...e.options].filter(o=>!o.disabled&&o.value&&o.value!==e.value).map(o=>({value:o.value,text:o.text})).slice(0,15)}});
return {url:location.href,title:document.title,links:links.slice(0,350),suggestions,selects,search:search?{name:search.name,method:search.form?.method||'get',action:search.form?.action||location.href}:null};
})()