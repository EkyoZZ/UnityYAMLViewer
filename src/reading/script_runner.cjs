// Small Legado-compatible host surface. No require/process is exposed to rules.
'use strict';
const fs = require('node:fs');
const vm = require('node:vm');
const decoder = new (require('node:string_decoder').StringDecoder)('utf8');
let pending = '';
function line() {
  while (!pending.includes('\n')) {
    const b = Buffer.alloc(4096), n = fs.readSync(0, b, 0, b.length, null);
    if (!n) throw new Error('Host disconnected');
    pending += decoder.write(b.subarray(0,n));
  }
  const i = pending.indexOf('\n'), result = pending.slice(0,i);
  pending = pending.slice(i+1); return result;
}
function send(value) { fs.writeSync(1, JSON.stringify(value)+'\n'); }
// Rhino's single-binding let-expression in an if-condition. Do not rewrite
// arbitrary let statements or guess at unsupported Mozilla extensions.
function normalizeRhino(code) {
  return code.replace(/^([ \t]*(?:(?:}\s*)?else\s+)?if\s*\()\s*let\s*\(\s*([A-Za-z_$][\w$]*)\s*=\s*([^()\r\n]*)\)\s*([^\r\n;{}]+?)(\)\s*{)/gm,
    (_,prefix,name,initializer,condition,suffix)=>`${prefix}((${name})=>(${condition}))(${initializer})${suffix}`);
}
try {
  const input = JSON.parse(line());
  let calls = 0, primitiveCalls = 0;
  const bridge = text => {
    try {
      if (typeof text !== 'string' || text.length > 12*1024*1024) return '{"error":"Invalid bridge input"}';
      const request=JSON.parse(text);
      if (typeof request.method==='string' && request.method.startsWith('java:')) {
        if (++primitiveCalls > 512) return '{"error":"Java operation limit exceeded"}';
        try { return JSON.stringify({value:javaPrimitive(request.method.slice(5), request.args)}); }
        catch (error) { return JSON.stringify({error:String(error.message)}); }
      }
      if (++calls > 64) return JSON.stringify({error:'Script host call limit exceeded'});
      send({rpc:request}); return line();
    } catch (_) { return JSON.stringify({error:'Script host request failed'}); }
  };
  Object.setPrototypeOf(bridge, null); Object.freeze(bridge);
  const context = vm.createContext(Object.assign(Object.create(null), {__input:JSON.stringify(input), __bridge:bridge}), {codeGeneration:{strings:true,wasm:false}});
  vm.runInContext(`
    const cfg=JSON.parse(__input); cfg.source ||= {}; cfg.book ||= {}; delete globalThis.__input;
    const callHost=__bridge; delete globalThis.__bridge;
    function rpc(method,args){const r=JSON.parse(callHost(JSON.stringify({method,args})));if(r.error)throw new Error(r.error);return r.value;}
    const changes=Object.create(null), localChanges=Object.create(null);
    globalThis.result=cfg.result;globalThis.src=cfg.content;globalThis.baseUrl=cfg.base;
    globalThis.key=cfg.key;globalThis.page=cfg.page;globalThis.book={...cfg.book,bookUrl:cfg.book.url,name:cfg.book.title};globalThis.chapter={title:cfg.title||''};
    globalThis.title=cfg.title||'';globalThis.nextChapterUrl='';
    const locals=Object.assign(Object.create(null),cfg.locals), stored=Object.assign(Object.create(null),cfg.stored);
    globalThis.source={...cfg.source,key:cfg.source.bookSourceUrl||'',get(k){return stored[k]??''},put(k,v){stored[k]=String(v);changes[k]=String(v);return v},getKey(){return this.key}};
    globalThis.java={
      toNumChapter(title){
        const match=String(title).match(/第([零〇一二两三四五六七八九十百千万]+)章/);
        if(!match)return String(title);
        let total=0, section=0, digits='';
        for(const ch of match[1]){
          const unit=({十:10,百:100,千:1000,万:10000})[ch];
          if(!unit){digits+=ch==='两'?2:ch==='〇'?0:'零一二三四五六七八九'.indexOf(ch);continue;}
          if(unit===10000){total+=(section+Number(digits)||1)*unit;section=0;}
          else section+=(Number(digits)||1)*unit;
          digits='';
        }
        return '第'+(total+section+Number(digits))+'章';
      },
      ajax(url){return rpc('ajax',[String(url)])},
      getString(rule,isUrl){return rpc('getString',[String(rule),Boolean(isUrl)])},
      getStringList(rule,isUrl){return rpc('getStringList',[String(rule),Boolean(isUrl)])},
      getElements(rule){return rpc('getElements',[String(rule)])},
      put(k,v){locals[k]=String(v);localChanges[k]=String(v);return v},get(k){return locals[k]??''},
      setContent(text){cfg.content=String(text);globalThis.src=cfg.content;rpc('setContent',[cfg.content]);},
      base64Decode(text){return rpc('base64Decode',[String(text)])},
      base64Encode(text){return rpc('base64Encode',[String(text)])},
      encodeURI(text){return encodeURIComponent(String(text))},
      toast(){},log(){},htmlFormat(text){return String(text)}
    };
    globalThis.console={log(){},warn(){},error(){}};
    // The isolated runner has no browser cookie store.
    globalThis.cookie={getCookie(){return ''},removeCookie(){rpc('removeCookie',[])}};
    globalThis.org={jsoup:{Jsoup:{parse(html){
      return {select(css){
        const rows=rpc('jsoupSelect',[String(html),String(css)]).map(row=>({
          text(){return row.text},
          attr(name){return Object.hasOwn(row.attrs,name)?row.attrs[name]:''}
        }));
        rows.size=()=>rows.length;
        return rows;
      }};
    }}}};
    globalThis.cache={get(k){return source.get('cache:'+k)},put(k,v){return source.put('cache:'+k,v)}};
    globalThis.__complete=function(value){return JSON.stringify({value: value===undefined?null:value,changes,localChanges});};
  `, context, {timeout:2000});
  vm.runInContext('('+installJava.toString()+')()', context, {timeout:2000});
  function runRule(code, filename, timeout) {
    let script;
    try {
      script = new vm.Script(normalizeRhino(code), {filename});
    } catch (error) {
      const line = /^(?:rule|jsLib):(\d+)/.exec(error.stack || '');
      throw new Error(`${filename}${line ? ':' + line[1] : ''} ${error.message}`);
    }
    return script.runInContext(context, {timeout});
  }
  if (input.lib) runRule(input.lib, 'jsLib', 3000);
  let result = runRule(input.code, 'rule', 5000);
  // Normalize inside the VM so object getters and toJSON remain time limited.
  context.__result=result;
  const output=vm.runInContext('__complete(__result)', context, {timeout:2000});
  send({done:JSON.parse(output)});
} catch (error) { send({error:String(error?.message||error).slice(0,2000)}); }
