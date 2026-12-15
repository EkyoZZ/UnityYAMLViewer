// Embedded before script_runner.cjs. The VM receives only JSON strings.
'use strict';
const crypto = require('node:crypto');
const zlib = require('node:zlib');
function javaPrimitive(method, args) {
  const [a,b,c,d,e] = args;
  const limit=1024*1024;
  function bytes(value) {
    if (!Array.isArray(value) || value.length>limit) throw Error('Invalid Java byte array');
    return Buffer.from(value);
  }
  function encoding(name) {
    const enc=String(name||'UTF-8').toLowerCase().replace(/[-_]/g,'');
    if (!['utf8','utf16le','ascii','latin1','iso88591'].includes(enc)) throw Error('Unsupported charset: '+enc);
    return enc==='iso88591'?'latin1':enc;
  }
  const signed=data=>{
    if(data.length>limit) throw Error('Java byte array too large');
    return Array.from(new Int8Array(data.buffer,data.byteOffset,data.length));
  };
  switch(method) {
    case 'encode': return signed(Buffer.from(String(a),encoding(b)));
    case 'decode': return bytes(a).toString(encoding(b));
    case 'base64': return bytes(a).toString('base64');
    case 'unbase64': return signed(Buffer.from(String(a),'base64'));
    case 'uuid': return crypto.randomUUID();
    case 'random':
      if(!Number.isInteger(a)||a<0||a>65536) throw Error('Invalid random byte count');
      return signed(crypto.randomBytes(a));
    case 'digest': {
      const name=String(a).toLowerCase().replace(/-/g,'');
      if(!['md5','sha1','sha256','sha384','sha512'].includes(name)) throw Error('Unsupported digest');
      return signed(crypto.createHash(name).update(bytes(b)).digest());
    }
    case 'gzip': return signed(zlib.gzipSync(bytes(a),{maxOutputLength:limit}));
    case 'gunzip': return signed(zlib.gunzipSync(bytes(a),{maxOutputLength:limit}));
    case 'aes': {
      if(!/^AES\/CBC\/(NoPadding|PKCS5Padding|PKCS7Padding)$/i.test(a)||![1,2].includes(b)) throw Error('Unsupported cipher');
      const key=bytes(c), iv=bytes(d);
      if(![16,24,32].includes(key.length)||iv.length!==16) throw Error('Invalid AES key or IV');
      const op=b===1?crypto.createCipheriv:crypto.createDecipheriv;
      const cipher=op('aes-'+key.length*8+'-cbc',key,iv);
      cipher.setAutoPadding(!/NoPadding$/i.test(a));
      return signed(Buffer.concat([cipher.update(bytes(e)),cipher.final()]));
    }
    default: throw Error('Unknown Java operation');
  }
}

// This function is serialized and executed inside the rule VM, never in Node's host realm.
function installJava() {
  const call=(name,...args)=>rpc('java:'+name,args);
  const bytes=v=>Array.from(v,x=>(Number(x)<<24)>>24);
  const size=n=>{
    if(!Number.isInteger(n)||n<0||n>1048576) throw Error('Invalid Java array size');
    return n;
  };
  class JString extends String {
    constructor(v='',...args) {
      if(Array.isArray(v)||ArrayBuffer.isView(v)){
        if(typeof args[0]==='number') v=v.slice(args[0],args[0]+args[1]);
        v=call('decode',bytes(v),typeof args.at(-1)==='string'?args.at(-1):'UTF-8');
      }
      super(v);
    }
    getBytes(enc){return call('encode',String(this),enc)}
    equals(other){return String(this)===String(other)}
  }
  class ByteArrayOutputStream {
    constructor(){this.data=[]}
    write(v,start=0,length=v.length){
      const part=typeof v==='number'?[v]:v.slice(start,start+length);
      size(this.data.length+part.length);
      this.data=this.data.concat(bytes(part));
    }
    toByteArray(){return this.data.slice()}
    toString(enc){return String(new JString(this.data,enc))}
    reset(){this.data=[]}
    flush(){}
    close(){}
  }
  class ByteArrayInputStream {
    constructor(v){this.data=bytes(v);this.at=0}
    read(dest,offset=0,length=dest?.length){
      if(this.at>=this.data.length)return -1;
      if(!dest)return this.data[this.at++]&255;
      const n=Math.min(length,this.data.length-this.at);
      for(let i=0;i<n;i++)dest[offset+i]=this.data[this.at++];
      return n;
    }
    readAllBytes(){const v=this.data.slice(this.at);this.at=this.data.length;return v}
    close(){}
  }
  class GZIPOutputStream extends ByteArrayOutputStream {
    constructor(out){super();this.out=out}
    finish(){if(this.out){this.out.write(call('gzip',this.data));this.out=null}}
    close(){this.finish()}
  }
  class GZIPInputStream extends ByteArrayInputStream {
    constructor(input){super(call('gunzip',input.readAllBytes()))}
  }
  class InputStreamReader {
    constructor(input,enc){this.text=String(new JString(input.readAllBytes(),enc))}
    close(){}
  }
  class BufferedReader {
    constructor(reader){this.lines=reader.text.split(/\r\n?|\n/);if(this.lines.at(-1)==='')this.lines.pop();this.at=0}
    readLine(){return this.lines[this.at++]??null}
    close(){}
  }
  class BigInteger {
    constructor(v,radix=10){
      if(typeof v==='number' && Array.isArray(radix)){
        this.n=new BigInteger([0,...radix]).n*BigInt(v);
      }else if(Array.isArray(v)||ArrayBuffer.isView(v)){
        if(v.length>2048)throw Error('Integer too large');
        this.n=BigInt.asIntN(v.length*8,BigInt('0x'+(Array.from(v,x=>(x&255).toString(16).padStart(2,'0')).join('')||'0')));
      }else{
        if(String(v).length>5000||![10,16].includes(radix))throw Error('Unsupported integer');
        this.n=BigInt(radix===16?'0x'+v:v);
      }
    }
    static valueOf(v){return new BigInteger(v)}
    toString(radix=10){return this.n.toString(radix)}
    add(v){return new BigInteger(this.n+v.n)}
    subtract(v){return new BigInteger(this.n-v.n)}
    multiply(v){return new BigInteger(this.n*v.n)}
    mod(v){if(v.n<=0n)throw Error('Invalid modulus');return new BigInteger((this.n%v.n+v.n)%v.n)}
    modPow(exp,mod){
      if(exp.n<0n||mod.n<=0n)throw Error('Invalid exponent or modulus');
      let n=exp.n,x=this.mod(mod).n,r=1n%mod.n;
      for(;n;n>>=1n){if(n&1n)r=r*x%mod.n;x=x*x%mod.n}
      return new BigInteger(r);
    }
    toByteArray(){
      const out=[];let x=this.n;
      while(x>127n||x< -128n){out.unshift(Number(BigInt.asIntN(8,x)));x>>=8n}
      out.unshift(Number(x));return out;
    }
  }
  BigInteger.ONE=new BigInteger(1);
  BigInteger.ZERO=new BigInteger(0);
  class SecureRandom {
    nextBytes(out){const a=call('random',out.length);for(let i=0;i<a.length;i++)out[i]=a[i]}
  }
  class MessageDigest extends ByteArrayOutputStream {
    static getInstance(name){const d=new MessageDigest();d.name=name;return d}
    update(...args){this.write(...args)}
    digest(v){if(v!==undefined)this.update(v);const r=call('digest',this.name,this.data);this.reset();return r}
  }
  class Key {constructor(data){this.data=bytes(data)}}
  class Cipher {
    static ENCRYPT_MODE=1;
    static DECRYPT_MODE=2;
    static getInstance(name){const c=new Cipher();c.name=name;return c}
    init(mode,key,iv){this.mode=mode;this.key=key.data;this.iv=iv.data}
    doFinal(v){return call('aes',this.name,this.mode,this.key,this.iv,bytes(v))}
  }
  class URLConnection {
    constructor(url){this.url=url;this.headers=Object.create(null);this.method='GET';this.body=new ByteArrayOutputStream()}
    setRequestMethod(method){this.method=String(method).toUpperCase()}
    setRequestProperty(k,v){this.headers[k]=String(v)}
    setDoOutput(on){if(on)this.method='POST'}
    setConnectTimeout(){} // The Rust client enforces timeouts.
    setReadTimeout(){}
    getOutputStream(){return this.body}
    connect(){
      if(this.input)return;
      if(!/^https?:\/\/[^{}\s]+$/i.test(this.url)||!['GET','POST'].includes(this.method))throw Error('Unsupported Java URL');
      const result=rpc('javaHttp',[this.url,this.method,this.headers,call('base64',this.body.data)]);
      this.input=new ByteArrayInputStream(call('unbase64',result.body));
      this.status=result.status;
    }
    getResponseCode(){this.connect();return this.status}
    getInputStream(){this.connect();return this.input}
    getContentEncoding(){return null} // HTTP compression is already handled by the host.
    disconnect(){}
  }
  class URL {constructor(url){this.url=String(url)}openConnection(){return new URLConnection(this.url)}}
  const Base64={
    getEncoder:()=>({encodeToString:v=>call('base64',bytes(v))}),
    getDecoder:()=>({decode:v=>call('unbase64',String(v))})
  };
  const Arrays={copyOfRange(v,start,end){
    if(start<0||start>v.length)throw Error('Invalid array range');
    return Array.from({length:size(end-start)},(_,i)=>v[start+i]??0);
  }};
  globalThis.Packages={
    android:{text:{TextUtils:{isEmpty:v=>v==null||String(v).length===0}}},
    java:{lang:{String:JString},math:{BigInteger},net:{URL},security:{MessageDigest,SecureRandom},
      nio:{charset:{Charset:{forName:String},StandardCharsets:{UTF_8:'UTF-8'}}},
      io:{ByteArrayInputStream,ByteArrayOutputStream,InputStreamReader,BufferedReader},
      util:{Arrays,Base64,UUID:{randomUUID:()=>call('uuid')},zip:{GZIPInputStream,GZIPOutputStream}}},
    javax:{crypto:{Cipher,spec:{SecretKeySpec:Key,IvParameterSpec:Key}}}
  };
  source.getVariable=()=>source.get('variable');
  source.setVariable=v=>source.put('variable',v);
}
