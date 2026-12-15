'use strict';
const vm = require('node:vm');
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const http = require('node:http');
const { spawn } = require('node:child_process');
const { once } = require('node:events');
const { discover, suffix, hash } = require('./bootstrap.cjs');
const { appleCategoryExtend, preserveAppleCategoryExtend, loadRuntime } = require('./bootstrap.cjs');
const { preserveCiyuanPlaybackStatus } = require('./bootstrap.cjs');

test('Ciyuan playback keeps actual authorization status without hiding other errors', async () => {
  const source = 'function create(){let t={};return{meta:{key:"animeciyuancheng"},async play(n){let o=String(n.body.id),c=o?await wb(t,`/v2/sections/${encodeURIComponent(o)}/play-url`):null,l=String(c?.url||"").trim();if(!l)throw new Error("no play URL");return{url:l}}}}async function wb(e,t,n=null){try{let c=globalThis.reply,l=c.data||{};return c.status<200||c.status>=300||Number(l?.code)!==0?(console.warn(`[AnimeCiYuanCheng] api failed`),null):l.data||{}}catch(o){return null}}async function next(){}globalThis.make=create;';
  const patched=preserveCiyuanPlaybackStatus(source);assert.notEqual(patched,source);
  assert.equal(preserveCiyuanPlaybackStatus(patched),patched);
  assert.equal(preserveCiyuanPlaybackStatus('unrelated source'),'unrelated source');
  const context={console:{warn(){}},reply:{status:401,data:{code:401}}};
  vm.runInNewContext(patched,context);const adapter=context.make();
  await assert.rejects(adapter.play({body:{id:'1'}}),error=>error.statusCode===401&&error.message.includes('登录'));
  context.reply={status:403,data:{code:403}};
  await assert.rejects(adapter.play({body:{id:'1'}}),error=>error.statusCode===403);
  context.reply={status:500,data:{code:500}};
  await assert.rejects(adapter.play({body:{id:'1'}}),error=>!error.statusCode&&error.message==='no play URL');
  context.reply={status:200,data:{code:0,data:{url:'https://example.invalid/a.m3u8'}}};
  assert.equal((await adapter.play({body:{id:'1'}})).url,'https://example.invalid/a.m3u8');
});

test('Apple real converUrl metadata keeps category-specific supported filters only', () => {
  const fixture = require('./fixtures/pingguo-categories.json');
  const [tv, movie, uhd] = fixture.data.map(item => appleCategoryExtend(item.converUrl));
  assert.deepEqual(Object.keys(tv), ['class', 'area', 'lang', 'year', 'extend_sort']);
  assert.ok(tv.class.split(',').includes('古装'));
  assert.ok(movie.class.split(',').includes('科幻'));
  assert.ok(!tv.class.split(',').includes('科幻'));
  assert.equal(movie.class.split(',').filter(value => value === '恐怖').length, 1);
  assert.equal(tv.extend_sort, '最新,最热,好评');
  assert.deepEqual(uhd, { extend_sort: '最新,最热,好评' });
  for (const raw of [null, '', 'bad JSON', '[]', '{"year":2025}', '{"class":" , "}']) {
    assert.deepEqual(appleCategoryExtend(raw), {});
  }
});

test('Apple runtime projection survives identifier changes without changing cache bytes', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'utv-apple-filters-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const data = require('./fixtures/pingguo-categories.json');
  for (const item of ['A', '$row']) {
    const entry = path.join(root, item + '.cjs');
    const source = `async function c(){return ${JSON.stringify(data)}};
      module.exports.home=async()=>{let y=((await c("/api/v3/drama/getCategory?orderBy=type_id"))?.data||[]).filter(${item}=>${item}.id&&${item}.name!=="公告").map(${item}=>({type_id:String(${item}.id),type_name:${item}.name}));return {class:y,filters:{}}};`;
    fs.writeFileSync(entry, source);
    const before = hash(fs.readFileSync(entry));
    const result = await loadRuntime(entry).home();
    assert.equal(result.class[0].type_extend.year.split(',')[0], '2026');
    assert.equal(result.class[1].type_extend.area.split(',')[1], '大陆');
    assert.equal(result.class[2].type_extend.class, undefined);
    assert.equal(hash(fs.readFileSync(entry)), before);
    assert.equal(preserveAppleCategoryExtend(preserveAppleCategoryExtend(source)), preserveAppleCategoryExtend(source));
  }
  const unknown = 'module.exports={start(){}}';
  assert.equal(preserveAppleCategoryExtend(unknown), unknown);
});

test('find public player subscription without executing page JavaScript', () => {
  const html = `urls:['http://user:pass@mobile.invalid/index.js.md5'],urls:['https://player.invalid/cat/index.js.md5?token=abc&amp;x=1']`;
  assert.equal(discover(html,'https://home.invalid/'), 'https://player.invalid/cat/index.js.md5?token=abc&x=1');
  assert.throws(() => discover('{"spider":"android.jar"}', 'https://home.invalid/'), /No CatPaw/);
  assert.throws(() => discover('https://a.invalid/a.js.md5 https://b.invalid/b.js.md5','https://home.invalid/'), /Multiple/);
  assert.equal(suffix('https://a.invalid/index.js.md5?token=x','.js.md5','.config.js.md5'), 'https://a.invalid/index.config.js.md5?token=x');
});

const script = Buffer.from(`const http=require('node:http');module.exports.start=async config=>{const server=http.createServer((req,res)=>{res.setHeader('Content-Type','application/json');res.end(JSON.stringify(config));});await new Promise(done=>server.listen(Number(process.env.PORT),'0.0.0.0',done));};`);
const config = Buffer.from(`module.exports={video:{sites:[{key:'demo',name:'Demo',api:'/spider/demo/3'}]}};`);
async function launch(source,root,...args) {
  const probe=http.createServer();probe.listen(0,'127.0.0.1');await once(probe,'listening');
  const port=probe.address().port;await new Promise(done=>probe.close(done));
  const child=spawn(process.execPath,[path.join(__dirname,'bootstrap.cjs'),source,root,String(port),...args],{stdio:['pipe','pipe','pipe'],windowsHide:true});
  let output='';let errors='';
  child.stderr.on('data',data=>{errors+=data.toString().slice(0,1000);});
  const status=await new Promise((resolve,reject)=>{
    const timer=setTimeout(()=>{child.kill();reject(Error('Fixture timeout: '+errors));},15000);
    child.stdout.on('data',data=>{
      output+=data;
      for(const line of output.split('\n'))if(line.startsWith('UTVBOX ')){
        try {const value=JSON.parse(line.slice(7));clearTimeout(timer);resolve(value);}catch{}
      }
    });
    child.once('error',e=>{clearTimeout(timer);reject(e);});
    child.once('exit',()=>{clearTimeout(timer);if(!output.includes('UTVBOX '))reject(Error(errors));});
  });
  const diagnostics = () => output.split('\n')
    .filter(line => line.startsWith('UTVBOX_DIAG '))
    .map(line => JSON.parse(line.slice('UTVBOX_DIAG '.length)));
  return {child,status,port,diagnostics};
}
async function stop(child) {if(child.exitCode!==null)return;const exited=once(child,'exit');child.stdin.end();await exited;}

test('UA discovery, verified cache, failed update, offline restore and corruption rejection', async t => {
  const root=fs.mkdtempSync(path.join(os.tmpdir(),'utvbox-test-'));let mode='good';let browser=false;
  const server=http.createServer((req,res)=>{
    const base=`http://127.0.0.1:${server.address().port}`;
    if(req.url==='/entry'){
      browser=req.headers['user-agent'].includes('Chrome/');res.writeHead(302,{Location:'/home'});res.end();return;
    }
    if(req.url==='/home'){res.end(`<script>const urls=['${base}/index.js.md5']</script>`);return;}
    if(mode==='offline'){res.writeHead(503);res.end();return;}
    const current=mode==='broken'?Buffer.from('throw Error("broken update")'):script;
    const data=req.url.startsWith('/index.config')?config:current;
    if(req.url.endsWith('.md5')){res.end(mode==='bad-md5'?'0'.repeat(32):hash(data,'md5'));return;}
    res.end(data);
  });
  server.listen(0,'127.0.0.1');await once(server,'listening');
  t.after(()=>{server.close();fs.rmSync(root,{recursive:true,force:true});});
  const source=`http://127.0.0.1:${server.address().port}/entry`;
  let run=await launch(source,root);assert.equal(run.status.ready,true);assert.equal(browser,true);
  assert.deepEqual(run.diagnostics(), []);
  assert.equal(run.status.offline,false);
  const response=await fetch(`http://127.0.0.1:${run.port}/config`);assert.equal((await response.json()).video.sites[0].key,'demo');
  await stop(run.child);
  const initial=fs.readFileSync(path.join(root,'current.json'),'utf8');
  mode='bad-md5';run=await launch(source,root);assert.equal(run.status.offline,true);await stop(run.child);
  assert.deepEqual(run.diagnostics(), [{stage:'download',code:'CHECKSUM'}]);
  assert.equal(fs.readFileSync(path.join(root,'current.json'),'utf8'),initial);
  mode='broken';run=await launch(source,root);assert.ok(run.status.error);await stop(run.child);
  assert.deepEqual(run.diagnostics(), [{stage:'start',code:'OTHER'}]);
  assert.equal(fs.readFileSync(path.join(root,'current.json'),'utf8'),initial);
  run=await launch(source,root,'--cached');assert.equal(run.status.ready,true);assert.equal(run.status.offline,true);await stop(run.child);
  assert.deepEqual(run.diagnostics(), []);
  mode='offline';run=await launch(source,root);assert.equal(run.status.offline,true);await stop(run.child);
  assert.deepEqual(run.diagnostics(), [{stage:'check',code:'HTTP',http:503}]);
  const record=JSON.parse(initial);fs.appendFileSync(path.join(root,record.generation,'index.cjs'),'tampered');
  run=await launch(source,root,'--cached');assert.ok(run.status.error);await stop(run.child);
  assert.deepEqual(run.diagnostics(), [{stage:'cached',code:'CHECKSUM'}]);
});

test('startup diagnostics omit raw subscription errors and preserve failure status', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'utv-diag-start-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const source = path.join(root, 'secret.js');
  fs.writeFileSync(source, `throw Object.assign(new Error('https://user:secret@local.invalid/track?id=secret'),
    {code:'not-a-code-secret', statusCode:999, cause:{code:'ENOTFOUND', path:'secret'}});`);
  fs.writeFileSync(path.join(root,'secret.config.js'), config);
  const run = await launch(source, path.join(root, 'cache'));
  try {
    assert.ok(run.status.error);
    assert.deepEqual(run.diagnostics(), [{stage:'start',code:'DNS'}]);
  } finally { await stop(run.child); }
});

test('a failed config check keeps its own stage when the script already downloaded', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'utv-diag-parallel-'));
  let finish;
  const downloaded = new Promise(resolve => { finish = resolve; });
  const server = http.createServer(async (req, res) => {
    if (req.url.startsWith('/index.config.js.md5')) {
      await downloaded;
      res.writeHead(503);
      res.end('private details');
    } else if (req.url.startsWith('/index.js.md5')) {
      res.end(hash(script,'md5'));
    } else {
      res.end(script);
      finish();
    }
  });
  server.listen(0,'127.0.0.1'); await once(server,'listening');
  t.after(() => { server.close(); fs.rmSync(root, {recursive:true, force:true}); });
  const run = await launch(`http://127.0.0.1:${server.address().port}/index.js.md5?token=secret`, root);
  try {
    assert.ok(run.status.error);
    assert.deepEqual(run.diagnostics(), [{stage:'check', code:'HTTP', http:503}, {stage:'cached',code:'MISSING'}]);
  } finally { await stop(run.child); }
});

test('uncaught exceptions and rejections exit normally with only fixed diagnostic fields', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'utv-diag-fatal-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  for (const [stage, action, code] of [
    ['runtime', 'throw Object.assign(new Error("secret"), {code:"EMFILE"})', 'RESOURCE'],
    ['rejection', 'Promise.reject(Object.assign(new Error("secret"),{code:"ECONNRESET"}))', 'RESET']
  ]) {
    const source = path.join(root, stage + '.js');
    fs.writeFileSync(source, script.toString().replace('res.setHeader', `if(req.url === '/fatal') {
      res.end('triggered'); setImmediate(() => { ${action} }); return;
    } res.setHeader`));
    fs.writeFileSync(path.join(root, stage + '.config.js'), config);
    const run = await launch(source, path.join(root, 'cache-' + stage));
    const timer = setTimeout(() => run.child.kill(), 5000);
    try {
      assert.ok(run.status.ready);
      const closed = once(run.child, 'close');
      await fetch(`http://127.0.0.1:${run.port}/fatal`).catch(() => {});
      const [exitCode] = await closed;
      assert.equal(exitCode, 1);
      assert.deepEqual(run.diagnostics(), [{stage,code}]);
    } finally { clearTimeout(timer); if (run.child.exitCode === null) run.child.kill(); }
  }
});


test('automatic recovery only accepts the original verified subscription generation', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'utv-recover-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const source = path.join(root, 'local.js');
  const companion = path.join(root, 'local.config.js');
  const cache = path.join(root, 'cache');
  fs.writeFileSync(source, script);
  fs.writeFileSync(companion, config);
  async function start(...args) {
    const run = await launch(source, cache, ...args);
    await stop(run.child);
    return run.status;
  }
  const first = await start();
  assert.equal(first.generation, hash(Buffer.concat([script, config])));
  fs.appendFileSync(companion, '\n// user refresh');
  const restored = await start('--cached', first.generation);
  assert.equal(restored.ready, true);
  assert.equal(restored.offline, true);
  assert.equal(restored.generation, first.generation);
  const refreshed = await start();
  assert.equal(refreshed.ready, true);
  assert.notEqual(refreshed.generation, first.generation);
  assert.ok((await start('--cached', first.generation)).error);
  assert.equal((await start('--cached')).generation, refreshed.generation);
  fs.appendFileSync(path.join(cache, refreshed.generation, 'index.config.cjs'), '\n// tampered');
  assert.ok((await start('--cached', refreshed.generation)).error);
});

test('local JS and companion config start offline without mandatory MD5 sidecars', async t => {
  const root=fs.mkdtempSync(path.join(os.tmpdir(),'utv-local-'));
  t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
  const local=path.join(root,'local.js');
  fs.writeFileSync(local,script);fs.writeFileSync(path.join(root,'local.config.js'),config);
  const run=await launch(local,path.join(root,'cache'));
  try {
    assert.equal(run.status.ready,true);assert.equal(run.status.offline,false);
    const response=await fetch(`http://127.0.0.1:${run.port}/config`);
    assert.equal((await response.json()).video.sites[0].key,'demo');
  } finally {await stop(run.child);}
  fs.writeFileSync(local+'.md5','0'.repeat(32));
  const rejected=await launch(local,path.join(root,'invalid-cache'));
  try {assert.ok(rejected.status.error);} finally {await stop(rejected.child);}
});


test('two local subscriptions keep independent configs and loopback services', async t => {
  const root=fs.mkdtempSync(path.join(os.tmpdir(),'utv-merged-'));
  t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
  const runs=[];
  try {
    for(const name of ['A','B']) {
      const local=path.join(root,name+'.js');fs.writeFileSync(local,script);
      fs.writeFileSync(path.join(root,name+'.config.js'),`module.exports={video:{sites:[{key:'same',name:'${name}',api:'/spider/same/3'}]}};`);
      runs.push(await launch(local,path.join(root,'cache-'+name)));
    }
    assert.notEqual(runs[0].port,runs[1].port);
    const configs=await Promise.all(runs.map(async run=>(await fetch(`http://127.0.0.1:${run.port}/config`)).json()));
    assert.deepEqual(configs.map(value=>value.video.sites[0].name),['A','B']);
  } finally {await Promise.all(runs.map(run=>stop(run.child)));}
});
