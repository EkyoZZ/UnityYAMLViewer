// CatPaw host protocol adapter. Downloaded source code runs only in this child process.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const http = require('node:http');
const Module = require('node:module');
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36';
const hash = (data, kind = 'sha256') => crypto.createHash(kind).update(data).digest('hex');
// Only fixed categories and HTTP status numbers may cross the diagnostic
// channel. Errors from downloaded scripts can contain signed URLs and tokens.
function reason(error) {
  for (let depth = 0; depth < 5 && error; depth++) {
    const status = error.statusCode;
    if (Number.isInteger(status) && status >= 100 && status <= 599) return {code:'HTTP', http:status};
    if (error.name === 'TimeoutError') return {code:'TIMEOUT'};
    switch (error.code) {
      case 'ETIMEDOUT': case 'UND_ERR_CONNECT_TIMEOUT': case 'UND_ERR_HEADERS_TIMEOUT':
      case 'UND_ERR_BODY_TIMEOUT': return {code:'TIMEOUT'};
      case 'ENOTFOUND': case 'EAI_AGAIN': return {code:'DNS'};
      case 'ECONNREFUSED': return {code:'REFUSED'};
      case 'ECONNRESET': case 'EPIPE': case 'UND_ERR_SOCKET': return {code:'RESET'};
      case 'ENETUNREACH': case 'EHOSTUNREACH': case 'ENETDOWN': return {code:'UNREACHABLE'};
      case 'CERT_HAS_EXPIRED': case 'DEPTH_ZERO_SELF_SIGNED_CERT': case 'ERR_TLS_CERT_ALTNAME_INVALID':
      case 'UNABLE_TO_VERIFY_LEAF_SIGNATURE': case 'UNABLE_TO_GET_ISSUER_CERT_LOCALLY': return {code:'TLS'};
      case 'ENOENT': case 'MODULE_NOT_FOUND': return {code:'MISSING'};
      case 'EACCES': case 'EPERM': return {code:'ACCESS'};
      case 'EADDRINUSE': return {code:'IN_USE'};
      case 'EMFILE': case 'ENFILE': case 'ENOBUFS': case 'ENOMEM': case 'ENOSPC':
      case 'EADDRNOTAVAIL': return {code:'RESOURCE'};
      case 'CHECKSUM': return {code:'CHECKSUM'};
      case 'CACHE_CHANGED': return {code:'CACHE_CHANGED'};
      case 'ERR_INVALID_URL': case 'INVALID': return {code:'INVALID'};
    }
    if (error instanceof SyntaxError) return {code:'INVALID'};
    error = error.cause ?? (Array.isArray(error.errors) ? error.errors[0] : undefined);
  }
  return {code:'OTHER'};
}
function diagnostic(stage, error) {
  let detail;
  try { detail = reason(error); } catch { detail = {code:'OTHER'}; }
  // An uncaught exception may terminate the process immediately.
  try { fs.writeSync(1, 'UTVBOX_DIAG ' + JSON.stringify({stage, ...detail}) + '\n'); } catch {}
}
let phase = 'start';
function checkedUrl(value) {
  const url = new URL(value);
  if (!['http:', 'https:'].includes(url.protocol)) throw Error('Only HTTP/HTTPS subscriptions are supported');
  return url;
}
function suffix(value, from, to) {
  if (!/^https?:/i.test(value)) {
    if (!value.endsWith(from)) throw Error('Invalid subscription suffix');
    return value.slice(0, -from.length) + to;
  }
  const url = checkedUrl(value);
  if (!url.pathname.endsWith(from)) throw Error('Invalid subscription suffix');
  url.pathname = url.pathname.slice(0, -from.length) + to;
  return url.href;
}
async function download(value, limit = 16 * 1024 * 1024) {
  if (!/^https?:/i.test(value)) {
    const stat = fs.statSync(value);
    if (!stat.isFile() || stat.size > limit) throw Error('Local subscription exceeds size limit');
    return {bytes: fs.readFileSync(value), url: value};
  }
  let url = checkedUrl(value);
  for (let hop = 0; hop < 8; hop++) {
    const headers = { 'User-Agent': UA, 'Cache-Control': 'no-cache' };
    if (url.username || url.password) {
      headers.Authorization = 'Basic ' + Buffer.from(decodeURIComponent(url.username) + ':' + decodeURIComponent(url.password)).toString('base64');
      url.username = ''; url.password = '';
    }
    const response = await fetch(url, { headers, redirect: 'manual', signal: AbortSignal.timeout(20000) });
    if ([301, 302, 303, 307, 308].includes(response.status)) {
      await response.body?.cancel();
      url = checkedUrl(new URL(response.headers.get('location'), url).href);
      continue;
    }
    if (!response.ok) {
      await response.body?.cancel();
      throw Object.assign(Error('Subscription HTTP ' + response.status), {statusCode: response.status});
    }
    const chunks = []; let size = 0;
    for await (const chunk of response.body) {
      size += chunk.length;
      if (size > limit) throw Error('Subscription exceeds size limit');
      chunks.push(chunk);
    }
    return { bytes: Buffer.concat(chunks), url: url.href };
  }
  throw Error('Too many subscription redirects');
}
function discover(text, base) {
  const urls = [...text.matchAll(/https?:\/\/[^\s<>"'`\\]+?\.js\.md5(?:\?[^\s<>"'`\\]*)?/gi)]
    .map(match => new URL(match[0].replaceAll('&amp;', '&'), base).href);
  const unique = [...new Set(urls)];
  const publicHttps = unique.filter(value => { const u = new URL(value); return u.protocol === 'https:' && !u.username && !u.password; });
  // Prefer the public player subscription over authenticated mobile mirrors.
  if (publicHttps.length === 1) return publicHttps[0];
  if (unique.length === 1) return unique[0];
  throw Error(unique.length ? 'Multiple JS subscriptions found; paste the player subscription URL' : 'No CatPaw JS subscription found; Android JAR configs are not supported');
}
async function resolve(value) {
  if (!/^https?:/i.test(value)) {
    const file = path.resolve(value);
    if (file.endsWith('.js.md5') || file.endsWith('.cjs.md5')) return file;
    if (file.endsWith('.js') || file.endsWith('.cjs')) return file + '.md5';
    throw Error('Select a local CatPaw JS subscription');
  }
  const u = checkedUrl(value);
  if (u.pathname.endsWith('.js.md5')) return u.href;
  if (u.pathname.endsWith('.js')) return suffix(u.href, '.js', '.js.md5');
  const response = await download(u.href);
  return discover(response.bytes.toString('utf8'), response.url);
}
async function verified(url, previous) {
  // Script and config checks run concurrently and can be in different stages.
  let step = 'check';
  try {
    status(step);
    const local = !/^https?:/i.test(url);
    const md5 = local && !fs.existsSync(url)
      ? hash((await download(suffix(url, '.md5', ''))).bytes, 'md5')
      : (await download(url, 1024)).bytes.toString('utf8').trim().toLowerCase();
    if (!/^[a-f0-9]{32}$/.test(md5)) throw Object.assign(Error('Invalid subscription MD5'), {code:'CHECKSUM'});
    if (previous && hash(previous, 'md5') === md5) return previous;
    step = 'download';
    if (phase === 'check' || phase === 'download') status(step);
    const bytes = (await download(suffix(url, '.md5', ''))).bytes;
    if (hash(bytes, 'md5') !== md5) throw Object.assign(Error('Subscription MD5 mismatch'), {code:'CHECKSUM'});
    return bytes;
  } catch (cause) {
    throw Object.assign(Error('Subscription verification failed', {cause}), {step});
  }
}
function cached(root, expectedGeneration) {
  const record = JSON.parse(fs.readFileSync(path.join(root, 'current.json'), 'utf8'));
  if (!/^[a-f0-9]{64}$/.test(record.generation)) throw Object.assign(Error('Invalid cache record'), {code:'INVALID'});
  if (expectedGeneration !== undefined && record.generation !== expectedGeneration) {
    throw Object.assign(Error('Cached subscription changed during recovery'), {code:'CACHE_CHANGED'});
  }
  const dir = path.join(root, record.generation);
  for (const name of ['index.cjs', 'index.config.cjs']) {
    if (hash(fs.readFileSync(path.join(dir, name))) !== record.hashes?.[name]) throw Object.assign(Error('Cached subscription checksum mismatch'), {code:'CHECKSUM'});
  }
  return { ...record, dir };
}
async function prepare(source, root) {
  status("resolve");
  const resolved = await resolve(source);
  let previous;
  try { previous = cached(root); } catch {}
  const readPrevious = name => previous ? fs.readFileSync(path.join(previous.dir, name)) : undefined;
  const [script, config] = await Promise.all([verified(resolved, readPrevious('index.cjs')), verified(resolved.endsWith('.cjs.md5') ? suffix(resolved, '.cjs.md5', '.config.cjs.md5') : suffix(resolved, '.js.md5', '.config.js.md5'), readPrevious('index.config.cjs'))]);
  const generation = hash(Buffer.concat([script, config]));
  const dir = path.join(root, generation);
  fs.mkdirSync(dir, { recursive: true });
  for (const [name, bytes] of [['index.cjs', script], ['index.config.cjs', config]]) {
    const temporary = path.join(dir, name + '.' + process.pid + '.tmp');
    fs.writeFileSync(temporary, bytes);
    fs.renameSync(temporary, path.join(dir, name));
  }
  return { resolved, generation, dir, hashes: { 'index.cjs': hash(script), 'index.config.cjs': hash(config) } };
}
function status(stage) { phase = stage; process.stdout.write("UTVBOX_STATUS " + JSON.stringify({stage}) + "\n"); }
function emit(value) { process.stdout.write('UTVBOX ' + JSON.stringify(value) + '\n'); }

// The CatPaw app adapter discards getCategory.converUrl while mapping classes.
// Preserve only the fields its category request actually forwards. The values
// come from the server on every home request, never from a built-in option list.
function appleCategoryExtend(raw) {
  try {
    const value = typeof raw === 'string' ? JSON.parse(raw) : raw;
    if (!value || typeof value !== 'object' || Array.isArray(value)) return {};
    const result = {};
    for (const key of ['class', 'area', 'lang', 'year', 'extend_sort']) {
      if (typeof value[key] !== 'string') continue;
      const options = [...new Set(value[key].split(',').map(item => item.trim()).filter(Boolean))];
      if (options.length) result[key] = options.join(',');
    }
    return result;
  } catch { return {}; }
}
function preserveAppleCategoryExtend(source) {
  // Match the endpoint and its adjacent class projection, independent of the
  // bundle's minified identifiers. Unknown future adapters remain untouched.
  const endpoint = '"/api/v3/drama/getCategory?orderBy=type_id"';
  const start = source.indexOf(endpoint);
  if (start < 0 || source.indexOf(endpoint, start + endpoint.length) >= 0) return source;
  const tail = source.slice(start, start + 800);
  const projection = /\.map\(([A-Za-z_$][\w$]*)=>\(\{type_id:String\(\1\.id\),type_name:\1\.name\}\)\)/;
  const match = projection.exec(tail);
  if (!match) return source;
  const item = match[1];
  const replacement = `.map(${item}=>({type_id:String(${item}.id),type_name:${item}.name,type_extend:(${appleCategoryExtend.toString()})(${item}.converUrl)}))`;
  const offset = start + match.index;
  return source.slice(0, offset) + replacement + source.slice(offset + match[0].length);
}
function preserveCiyuanPlaybackStatus(source) {
  const marker = 'meta:{key:"animeciyuancheng"';
  const start = source.indexOf(marker);
  if (start < 0 || source.indexOf(marker, start + marker.length) >= 0) return source;
  const playStart = source.indexOf('async play(', start);
  const play = source.slice(playStart, source.indexOf('async function ', playStart));
  const call = /await ([\w$]+)\(([\w$]+),`\/v2\/sections\//.exec(play);
  const missing = /if\(!([\w$]+)\)throw new Error\(("[^"\n]+")\)/.exec(play);
  if (!call || !missing || play.length > 1800) return source;
  const apiStart = source.indexOf(`async function ${call[1]}(`, start);
  const apiEnd = source.indexOf('async function ', apiStart + 15);
  const api = source.slice(apiStart, apiEnd);
  const signature = new RegExp(`async function ${call[1].replace(/[$]/g, '\\$&')}\\(([\\w$]+),[^)]*\\)\\{try\\{`).exec(api);
  const status = /return ([\w$]+)\.status<200\|\|\1\.status>=300\|\|Number\(([\w$]+)\?\.code\)!==0/.exec(api);
  if (apiStart < 0 || apiEnd < 0 || !signature || !status || !api.includes('[AnimeCiYuanCheng] api failed')) return source;
  const state = signature[1];
  const updatedApi = api.replace(signature[0], signature[0].replace('{try{', `{${state}.__utvboxStatus=0;${state}.__utvboxCode=0;try{`))
    .replace(status[0], `${state}.__utvboxStatus=${status[1]}.status;${state}.__utvboxCode=Number(${status[2]}?.code);${status[0]}`);
  const context = call[2];
  const updatedPlay = play.replace(missing[0], `if(!${missing[1]}){if(${context}.__utvboxStatus===401||${context}.__utvboxCode===401)throw Object.assign(new Error("次元播放需要登录或登录授权已失效"),{statusCode:401});if(${context}.__utvboxStatus===403||${context}.__utvboxCode===403)throw Object.assign(new Error("次元播放请求被拒绝"),{statusCode:403});throw new Error(${missing[2]})}`);
  return source.replace(api, updatedApi).replace(play, updatedPlay);
}
function loadRuntime(entry) {
  // Apply the compatibility projection in memory after checksum verification.
  // Keep the downloaded bytes and their cache hashes intact, including offline.
  const original = Module._extensions['.js'];
  Module._extensions['.js'] = function (module, filename) {
    if (filename !== entry) return original(module, filename);
    module._compile(preserveCiyuanPlaybackStatus(preserveAppleCategoryExtend(fs.readFileSync(filename, 'utf8'))), filename);
  };
  try { return require(entry); }
  finally { Module._extensions['.js'] = original; }
}
async function main() {
  const [source, root, port, mode, expectedGeneration] = process.argv.slice(2);
  fs.mkdirSync(root, { recursive: true });
  let record; let offline = false;
  if (mode !== '--cached') {
    try { record = await prepare(source, root); }
    catch (error) {
      diagnostic(error?.step === 'check' || error?.step === 'download' ? error.step : phase, error);
    }
  }
  if (!record) {
    status("cached");
    record = cached(root, mode === '--cached' ? expectedGeneration : undefined);
    offline = true;
  }
  phase = 'start';
  process.env.CATVOD_DISABLE_AUTOSTART = '1';
  process.env.DEV_HTTP_PORT = port;
  process.env.PORT = port;
  process.env.HOST = '127.0.0.1';
  process.env.DEV_HTTP_HOST = '127.0.0.1';
  process.env.NODE_PATH = path.join(root, 'data');
  process.env.CATPAW_DATA_DIR = process.env.NODE_PATH;
  fs.mkdirSync(process.env.NODE_PATH, { recursive: true });
  const create = http.createServer.bind(http);
  http.createServer = (...args) => {
    const server = create(...args);
    const listen = server.listen;
    server.listen = function (...values) {
      if (values[0] && typeof values[0] === 'object') values[0] = { ...values[0], host: '127.0.0.1' };
      else if (typeof values[0] === 'number') {
        if (typeof values[1] === 'string') values[1] = '127.0.0.1';
        else values.splice(1, 0, '127.0.0.1');
      }
      return Reflect.apply(listen, this, values);
    };
    return server;
  };
  globalThis.catServerFactory = handler => http.createServer(handler);
  globalThis.catDartServerPort = () => 0;
  status("start");
  const loaded = loadRuntime(path.join(record.dir, 'index.cjs'));
  const runtime = typeof loaded.start === 'function' ? loaded : loaded.default;
  if (typeof runtime?.start !== 'function') throw Object.assign(Error('Not a CatPaw service module'), {code:'INVALID'});
  const companion = require(path.join(record.dir, 'index.config.cjs'));
  await runtime.start(companion.default ?? companion);
  // Commit only after the service has actually exposed a valid configuration.
  status("verify");
  let healthy = false; let lastError;
  for (let i = 0; i < 80; i++) {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/config`, { signal: AbortSignal.timeout(1000) });
      const config = await response.json().catch(error => {
        if (!response.ok) throw Object.assign(error, {statusCode: response.status});
        throw error;
      });
      if (response.ok && Array.isArray(config.video?.sites)) { healthy = true; break; }
      lastError = response.ok ? {code:'INVALID'} : {statusCode:response.status};
    } catch (error) { lastError = error; }
    await new Promise(done => setTimeout(done, 250));
  }
  if (!healthy) throw Error('CatPaw service did not expose /config', {cause:lastError});
  if (!offline) {
    phase = 'commit';
    const { dir, ...stored } = record;
    const temporary = path.join(root, 'current.' + process.pid + '.next.json');
    fs.writeFileSync(temporary, JSON.stringify(stored));
    fs.renameSync(temporary, path.join(root, 'current.json'));
  }
  phase = 'runtime';
  emit({ ready: true, resolved: record.resolved, generation: record.generation, offline });
  // The parent closes stdin when its owning project or application closes.
  process.stdin.resume();
  process.stdin.once('end', () => process.exit(0));
}
if (require.main === module) {
  // Monitor only. Do not swallow fatal exceptions or change rejection policy.
  process.on('uncaughtExceptionMonitor', (error, origin) => {
    diagnostic(origin === 'unhandledRejection' ? 'rejection' : phase, error);
  });
  main().catch(error => {
    diagnostic(phase, error);
    emit({ error: 'JS subscription refresh/start failed; no usable cache or incompatible service' });
    process.exit(1);
  });
}
module.exports = { discover, suffix, hash, checkedUrl, appleCategoryExtend, preserveAppleCategoryExtend, preserveCiyuanPlaybackStatus, loadRuntime };
