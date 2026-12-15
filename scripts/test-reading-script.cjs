// Run with an existing Node.js 22+; does not compile the application.
const {spawn}=require('node:child_process');
const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const runner=path.join(__dirname,'../src/reading/script_runner.cjs');
const embedded=fs.readFileSync(path.join(__dirname,'../src/reading/java_compat.cjs'),'utf8')+'\n'+fs.readFileSync(runner,'utf8');
function run(code, options={}, host=()=>{throw new Error('Unexpected host call')}) {
  return new Promise((resolve,reject)=>{
    const [major,minor]=process.versions.node.split('.').map(Number);
    const permission=major===22&&minor<13?'--experimental-permission':'--permission';
    const child=spawn(process.execPath,[permission,'--max-old-space-size=128','-e',embedded],{windowsHide:true});
    let buffer='',output;const calls=[];
    const timer=setTimeout(()=>{child.kill();reject(new Error('Runner timed out'));},10000);
    child.on('error',reject);
    child.stdout.setEncoding('utf8');
    child.stdout.on('data',chunk=>{
      buffer+=chunk;let i;
      while((i=buffer.indexOf('\n'))>=0){
        const message=JSON.parse(buffer.slice(0,i));buffer=buffer.slice(i+1);
        if(message.rpc){
          calls.push(message.rpc);let reply;
          try{reply={value:host(message.rpc)}}catch(e){reply={error:e.message}}
          child.stdin.write(JSON.stringify(reply)+'\n');
        } else { output=message; }
      }
    });
    child.stderr.resume();
    child.on('exit',()=>{clearTimeout(timer);output?resolve({output,calls}):reject(new Error('Runner exited without output'));});
    const input={code,result:'hello',content:'<p>body</p>',lib:'',source:{bookSourceUrl:'https://example.org'},base:'https://example.org/books/1',key:'小说',page:2,book:{title:'Book',url:'https://example.org/books/1'},stored:{line:'old'},locals:{},...options};
    const bytes=Buffer.from(JSON.stringify(input)+'\n');
    // Deliberately split UTF-8 code points across input chunks.
    for(let i=0;i<bytes.length;i+=4093)child.stdin.write(bytes.subarray(i,i+4093));
  });
}
(async()=>{
  let {output}=await run('result.toUpperCase()');assert.equal(output.done.value,'HELLO');
  ({output}=await run('source.put("line","new");java.put("author","甲");[source.get("line"),java.get("author"),book.bookUrl]'));
  assert.deepEqual(output.done.value,['new','甲','https://example.org/books/1']);assert.equal(output.done.changes.line,'new');assert.equal(output.done.localChanges.author,'甲');
  const rpc=await run('java.getString("p@text")+java.ajax("/api")',{},request=>request.method==='ajax'?'网络':'正文');
  assert.equal(rpc.output.done.value,'正文网络');assert.deepEqual(rpc.calls.map(c=>c.method),['getString','ajax']);
  ({output}=await run('result',{result:'汉字🙂'.repeat(5000)}));assert.equal(output.done.value,'汉字🙂'.repeat(5000));
  ({output}=await run('typeof process+":"+typeof require'));assert.equal(output.done.value,'undefined:undefined');
  ({output}=await run('java.ajax("/bad")',{},()=>{throw new Error('HTTP 404')}));assert.match(output.error,/HTTP 404/);
  ({output}=await run('helper(result)',{lib:'function helper(text){return text+"!"}'}));assert.equal(output.done.value,'hello!');
  ({output}=await run(`(function(){var L=String(source.get('ijLine')||'');if(!L)L='http://177.5.49.192';var h=java.ajax(L+'/');var m=h.match(/action=['"](\\/search[^'"]*\\.html)['"]/);return m?L+m[1]:L+'/search7e.html'})()`,{stored:{}},request=>request.method==='ajax'?"<form action='/search77.html'>":""));
  assert.equal(output.done.value,'http://177.5.49.192/search77.html');
  ({output}=await run('pick({data_list:[1,2]})',{lib:`function pick($){
  if ($.book_shelf_info) {return $.book_shelf_info;}
  else if (let (list = $.data_list) list != 0 && $.data_list != undefined) {return $.data_list;}
  return [];
}`}));assert.deepEqual(output.done.value,[1,2]);
  const compatibility=fs.readFileSync(path.join(__dirname,'../src/reading/regex_compat.js'),'utf8');
  const regexCode=(pattern,replacement,capture)=>`(${compatibility})(${JSON.stringify(pattern)},${JSON.stringify(replacement)},${capture})`;
  ({output}=await run(regexCode('\\（.*|\\(.*','',false),{result:'书名（完结）'}));assert.equal(output.done.value,'书名');
  ({output}=await run(regexCode('(?<=id=)(\\d+)','$1.txt',true),{result:'id=42'}));assert.equal(output.done.value,'42.txt');
  ({output}=await run(regexCode('([a-z])\\1','<$1>',false),{result:'book'}));assert.equal(output.done.value,'b<o>k');
  ({output}=await run('while(true){}'));assert.match(output.error,/timed out/i);
  const check=async(code,expected,host)=>{
    const {output}=await run('const J=Packages.java;'+code,{},host);
    assert.equal(output.error,undefined);
    assert.deepEqual(output.done.value,expected);
  };
  await check(`const b=new J.lang.String('甲🙂').getBytes('UTF-8');
    const s=J.util.Base64.getEncoder().encodeToString(b);
    [b[0],String(new J.lang.String(J.util.Base64.getDecoder().decode(s))),Packages.android.text.TextUtils.isEmpty('')]`,[-25,'甲🙂',true]);
  await check(`const d=J.security.MessageDigest.getInstance('MD5');
    d.update(new J.lang.String('abc').getBytes());
    new J.math.BigInteger(1,d.digest()).toString(16)`,'900150983cd24fb0d6963f7d28e17f72');
  await check(`const o=new J.io.ByteArrayOutputStream(),z=new J.util.zip.GZIPOutputStream(o);
    z.write(new J.lang.String('甲\\n乙').getBytes());z.finish();z.close();
    const r=new J.io.BufferedReader(new J.io.InputStreamReader(new J.util.zip.GZIPInputStream(new J.io.ByteArrayInputStream(o.toByteArray()))));
    [r.readLine(),r.readLine(),r.readLine()]`,['甲','乙',null]);
  await check(`const B=J.math.BigInteger;
    [new B('4').modPow(B.valueOf(13),B.valueOf(497)).toString(),B.valueOf(128).toByteArray(),J.util.Arrays.copyOfRange([5,6],1,4)]`,['445',[0,-128],[6,0,0]]);
  await check(`const C=Packages.javax.crypto,c=C.Cipher.getInstance('AES/CBC/PKCS5Padding'),
    key=new C.spec.SecretKeySpec(Array(16).fill(1)),iv=new C.spec.IvParameterSpec(Array(16).fill(2));
    c.init(1,key,iv);const buf=c.doFinal([1,2,-1]);c.init(2,key,iv);c.doFinal(buf)`,[1,2,-1]);
  await check(`const c=new J.net.URL('https://example.org/test').openConnection();
    c.setRequestMethod('POST');c.getOutputStream().write([1,2]);[c.getResponseCode(),String(new J.lang.String(c.getInputStream().readAllBytes()))]`,
    [201,'ok'],q=>{assert.deepEqual(q.args,['https://example.org/test','POST',{},'AQI=']);return {status:201,body:'b2s='}});
  await check(`source.setVariable('test');[source.getVariable(),J.util.UUID.randomUUID().length,typeof J.lang.Runtime,typeof J.io.File]`,['test',36,'undefined','undefined']);
  ({output}=await run("new Packages.java.net.URL('file:///test').openConnection().connect()"));
  assert.match(output.error,/Unsupported Java URL/);
  ({output}=await run("const a = 1;\nconst b = ;"));
  assert.match(output.error,/rule:2 /);
  await check(`['第一章 开始','第十二章','第一百零二章','第二七五一章'].map(result=>result.replace(/第.+?章/g,java.toNumChapter(result)))`,['第1章 开始','第12章','第102章','第2751章']);
  await check("this.cookie.getCookie('https://example.org')",'');
  await check("const links=org.jsoup.Jsoup.parse('<a>hi</a>').select('a'); [links.size(),links.length,links[0].text(),links[0].attr('href')]",[1,1,'hi','/book'],q=>{assert.equal(q.method,'jsoupSelect');return [{text:'hi',attrs:{href:'/book'}}]});
  console.log('25 reading Node bridge scenarios passed (no network; mocked host APIs).');
})().catch(error=>{console.error(error);process.exitCode=1;});
