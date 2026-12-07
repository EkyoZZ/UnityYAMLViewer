'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const http = require('node:http');
const { spawn } = require('node:child_process');
const { once } = require('node:events');
const { discover, suffix, hash } = require('./bootstrap.cjs');

test('find public player subscription without executing page JavaScript', () => {
  const html = `urls:['http://user:pass@mobile.invalid/index.js.md5'],urls:['https://player.invalid/cat/index.js.md5?token=abc&amp;x=1']`;
  assert.equal(discover(html,'https://home.invalid/'), 'https://player.invalid/cat/index.js.md5?token=abc&x=1');
  assert.throws(() => discover('{"spider":"android.jar"}', 'https://home.invalid/'), /No CatPaw/);
  assert.throws(() => discover('https://a.invalid/a.js.md5 https://b.invalid/b.js.md5','https://home.invalid/'), /Multiple/);
  assert.equal(suffix('https://a.invalid/index.js.md5?token=x','.js.md5','.config.js.md5'), 'https://a.invalid/index.config.js.md5?token=x');
});

const script = Buffer.from(`const http=require('node:http');module.exports.start=async config=>{const server=http.createServer((req,res)=>{res.setHeader('Content-Type','application/json');res.end(JSON.stringify(config));});await new Promise(done=>server.listen(Number(process.env.PORT),'0.0.0.0',done));};`);
const config = Buffer.from(`module.exports={video:{sites:[{key:'demo',name:'Demo',api:'/spider/demo/3'}]}};`);
async function launch(source,root,mode) {
  const probe=http.createServer();probe.listen(0,'127.0.0.1');await once(probe,'listening');
  const port=probe.address().port;await new Promise(done=>probe.close(done));
  const child=spawn(process.execPath,[path.join(__dirname,'bootstrap.cjs'),source,root,String(port),...(mode?[mode]:[])],{stdio:['pipe','pipe','pipe'],windowsHide:true});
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
  return {child,status,port};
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
  assert.equal(run.status.offline,false);
  const response=await fetch(`http://127.0.0.1:${run.port}/config`);assert.equal((await response.json()).video.sites[0].key,'demo');
  await stop(run.child);
  const initial=fs.readFileSync(path.join(root,'current.json'),'utf8');
  mode='bad-md5';run=await launch(source,root);assert.equal(run.status.offline,true);await stop(run.child);
  assert.equal(fs.readFileSync(path.join(root,'current.json'),'utf8'),initial);
  mode='broken';run=await launch(source,root);assert.ok(run.status.error);await stop(run.child);
  assert.equal(fs.readFileSync(path.join(root,'current.json'),'utf8'),initial);
  run=await launch(source,root,'--cached');assert.equal(run.status.ready,true);assert.equal(run.status.offline,true);await stop(run.child);
  mode='offline';run=await launch(source,root);assert.equal(run.status.offline,true);await stop(run.child);
  const record=JSON.parse(initial);fs.appendFileSync(path.join(root,record.generation,'index.cjs'),'tampered');
  run=await launch(source,root,'--cached');assert.ok(run.status.error);await stop(run.child);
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
