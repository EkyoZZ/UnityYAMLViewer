//! Node subprocess bridge for a bounded, explicitly supported Legado API subset.
use super::{engine, library};
use base64::Engine;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

#[derive(Default, Clone)]
struct Context {
    source_routes: std::collections::BTreeMap<String, u8>,
    expired_certificate_sources: std::collections::BTreeSet<String>,
    root: PathBuf,
    source: Value,
    base: String,
    key: String,
    page: usize,
    book: Value,
    book_key: String,
    cancel: Option<Arc<AtomicBool>>,
    depth: usize,
}
thread_local! { static CONTEXT: RefCell<Context> = RefCell::new(Context::default()); }
pub(super) fn worker(root: PathBuf, cancel: Arc<AtomicBool>) {
    // Security preferences must not disappear because an unrelated cached book
    // fails the full library's record validation.
    let expired_certificate_sources = library::load_expired_certificate_sources(&root);
    let source_routes = library::load_source_routes(&root);
    CONTEXT.with(|context| {
        let mut context = context.borrow_mut();
        context.root = root;
        context.expired_certificate_sources = expired_certificate_sources;
        context.source_routes = source_routes;
        context.cancel = Some(cancel);
    });
}
pub(super) fn source_route(source: &Value) -> u8 {
    if !engine::supports_route_switch(engine::field(source, "bookSourceUrl")) { return 0; }
    CONTEXT.with(|c| c.borrow().source_routes.get(engine::field(source, "bookSourceUrl")).copied().filter(|mode| *mode <= 3).unwrap_or(0))
}
pub(super) fn allows_expired_certificate(source: &Value) -> bool {
    CONTEXT.with(|c| c.borrow().expired_certificate_sources.contains(engine::field(source, "bookSourceUrl")))
}
pub(super) fn transport_context() -> impl FnOnce() + Send + 'static {
    let snapshot = CONTEXT.with(|c| c.borrow().clone());
    move || CONTEXT.with(|c| *c.borrow_mut() = snapshot)
}
pub(super) fn current_source() -> Value {
    CONTEXT.with(|c| c.borrow().source.clone())
}
pub(super) fn request(source: &Value, base: &str, key: &str, page: usize) {
    CONTEXT.with(|context| {
        let mut context = context.borrow_mut();
        context.source = source.clone();
        context.base = base.into();
        context.key = key.into();
        context.page = page;
    });
}
pub(super) fn base(url: &str) {
    CONTEXT.with(|c| c.borrow_mut().base = url.into());
}
pub(super) fn is_cancelled() -> bool {
    CONTEXT.with(|c| c.borrow().cancel.as_ref().is_some_and(|flag| flag.load(Ordering::Relaxed)))
}
pub(super) fn book(book: &engine::Book) {
    CONTEXT.with(|c| {
        let mut c = c.borrow_mut();
        c.book = serde_json::to_value(book).unwrap_or_default();
        c.book_key = book.url.clone();
    });
}
fn variables(context: &Context) -> Option<PathBuf> {
    (!context.root.as_os_str().is_empty()).then(|| {
        context.root.join("source-variables").join(format!(
            "{}.json",
            library::id(engine::field(&context.source, "bookSourceUrl").as_bytes())
        ))
    })
}
fn load(context: &Context) -> Value {
    variables(context)
        .and_then(|path| std::fs::File::open(path).ok())
        .and_then(|file| engine::limited(file, 1024 * 1024).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_else(|| json!({"stored":{},"books":{}}))
}
fn persist(context: &Context, output: &Value) -> Result<(), String> {
    static SAVE: Mutex<()> = Mutex::new(());
    let _lock = SAVE.lock().map_err(|_| "源变量保存锁不可用")?;
    if let Some(path) = variables(context) {
        let mut data = load(context);
        for (section, changes) in [
            ("stored", &output["changes"]),
            ("books", &output["localChanges"]),
        ] {
            if let Some(changes) = changes.as_object().filter(|v| !v.is_empty()) {
                let target = if section == "stored" {
                    &mut data["stored"]
                } else {
                    &mut data["books"][&context.book_key]
                };
                if !target.is_object() {
                    *target = json!({});
                }
                for (key, value) in changes {
                    target[key] = value.clone();
                }
            }
        }
        let bytes = serde_json::to_vec(&data).map_err(|e| e.to_string())?;
        if bytes.len() > 1024 * 1024 {
            return Err("书源变量超过1MiB上限".into());
        }
        if output["changes"].as_object().is_some_and(|v| !v.is_empty())
            || output["localChanges"]
                .as_object()
                .is_some_and(|v| !v.is_empty())
        {
            library::write(&path, &bytes)?;
        }
    }
    Ok(())
}
pub(super) fn get(name: &str) -> String {
    CONTEXT.with(|context| {
        let context = context.borrow();
        engine::field(&load(&context)["books"][&context.book_key], name).to_owned()
    })
}
pub(super) fn put(name: &str, value: &str) -> Result<(), String> {
    CONTEXT.with(|context| persist(&context.borrow(), &json!({"localChanges":{name:value}})))
}
pub(super) fn available() -> Result<(), String> {
    crate::node_component::path()
        .map(|_| ())
        .ok_or_else(|| "请先在设置中下载或选择 Node.js 组件".into())
}
pub(super) fn string(value: Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value,
        Value::Array(values) => values
            .into_iter()
            .map(string)
            .collect::<Vec<_>>()
            .join("\n"),
        other => other.to_string(),
    }
}
pub(super) fn expand(template: &str) -> Result<String, String> {
    expand_text(template, "")
}
pub(super) fn expand_text(template: &str, content: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut remaining = template;
    while let Some(start) = remaining.find("{{") {
        result.push_str(&remaining[..start]);
        let expression = &remaining[start + 2..];
        let bytes = expression.as_bytes();
        let mut depth = 0usize;
        let mut quote = 0u8;
        let mut escape = false;
        let mut end = None;
        let mut i = 0;
        while i < bytes.len() {
            let ch = bytes[i];
            if quote != 0 {
                if escape {
                    escape = false;
                } else if ch == b'\\' {
                    escape = true;
                } else if ch == quote {
                    quote = 0;
                }
            } else if matches!(ch, b'\'' | b'"' | b'`') {
                quote = ch;
            } else if ch == b'{' {
                depth += 1;
            } else if ch == b'}' {
                if depth > 0 {
                    depth -= 1;
                } else if bytes.get(i + 1) == Some(&b'}') {
                    end = Some(i);
                    break;
                }
            }
            i += 1;
        }
        let end = end.ok_or("动态表达式括号不完整")?;
        let expr = expression[..end].trim();
        if let Some(rule) = expr.strip_prefix("@@") {
            result.push_str(&engine::extract(content, rule)?.join("\n"));
        } else {
            result.push_str(&string(eval(
                expr,
                Value::String(content.to_owned()),
                content,
            )?));
        }
        remaining = &expression[end + 2..];
    }
    result.push_str(remaining);
    Ok(result)
}
pub(super) fn eval(code: &str, result: Value, content: &str) -> Result<Value, String> {
    eval_inner(code, result, content, true)
}
pub(super) fn eval_without_library(
    code: &str,
    result: Value,
    content: &str,
) -> Result<Value, String> {
    eval_inner(code, result, content, false)
}
fn eval_inner(
    code: &str,
    result: Value,
    content: &str,
    with_library: bool,
) -> Result<Value, String> {
    let context = CONTEXT.with(|c| c.borrow().clone());
    if context.depth >= 6 {
        return Err("书源脚本嵌套超过上限".into());
    }
    let node = crate::node_component::path().ok_or("请先在设置中下载或选择 Node.js 组件")?;
    let stored = load(&context);
    let lib = if with_library {
        format!(
            "{}\n{}",
            engine::field(&context.source, "jsLib"),
            engine::field(&context.source, "mainJs")
        )
    } else {
        String::new()
    };
    let input = json!({"code":code,"result":result,"content":content,"lib":lib,"source":context.source,"base":context.base,"key":context.key,"page":context.page,"book":context.book,"stored":stored["stored"],"locals":stored["books"][&context.book_key]});
    let bytes = serde_json::to_vec(&input).map_err(|e| e.to_string())?;
    if bytes.len() > 12 * 1024 * 1024 {
        return Err("书源脚本输入过大".into());
    }
    let permission = crate::node_component::permission_flag(&node)?;
    let mut child = crate::media_tools::command(&node)
        .args([
            permission,
            "--max-old-space-size=128",
            "-e",
            concat!(
                include_str!("java_compat.cjs"),
                "\n",
                include_str!("script_runner.cjs")
            ),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{e}\nnode_spawn: {}", node.display()))?;
    let stdout = child.stdout.take().ok_or("脚本输出不可用")?;
    let mut stdin = child.stdin.take().ok_or("脚本输入不可用")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            let read = reader
                .by_ref()
                .take(12 * 1024 * 1024 + 1)
                .read_line(&mut line);
            if read.is_err() || line.is_empty() {
                break;
            }
            if line.len() > 12 * 1024 * 1024 {
                let _ = tx.send(Err("脚本输出过大".into()));
                break;
            }
            let message = serde_json::from_str::<Value>(&line).map_err(|e| e.to_string());
            if tx.send(message).is_err() {
                break;
            }
        }
    });
    CONTEXT.with(|c| c.borrow_mut().depth += 1);
    let outcome = (|| {
        stdin
            .write_all(&bytes)
            .and_then(|_| stdin.write_all(b"\n"))
            .map_err(|e| e.to_string())?;
        let start = Instant::now();
        let mut calls = 0;
        let mut document = content.to_owned();
        loop {
            if start.elapsed() > Duration::from_secs(30) {
                return Err("书源脚本执行超时".into());
            }
            if context
                .cancel
                .as_ref()
                .is_some_and(|c| c.load(Ordering::Relaxed))
            {
                return Err("任务已取消".into());
            }
            let message = match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(value) => value?,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err("书源脚本进程中断".into()),
            };
            if let Some(error) = message["error"].as_str() {
                if error == "Packages is not defined" {
                    return Err(format!(
                        "{}\n{error}",
                        crate::localization::tr("此书源需要暂不支持的 Java 接口，请尝试跨站搜索")
                    ));
                }
                return Err(format!("书源脚本: {error}"));
            }
            if message.get("done").is_some() {
                persist(&context, &message["done"])?;
                return Ok(message["done"]["value"].clone());
            }
            calls += 1;
            if calls > 64 {
                return Err("书源脚本接口调用超过上限".into());
            }
            let rpc = &message["rpc"];
            let args = &rpc["args"];
            let arg = |i| args[i].as_str().unwrap_or("");
            let reply: Result<Value, String> = (|| match engine::field(rpc, "method") {
                "javaHttp" => {
                    let url = reqwest::Url::parse(arg(0)).map_err(|e| e.to_string())?;
                    if !matches!(url.scheme(), "https" | "http")
                        || !url.username().is_empty()
                        || url.password().is_some()
                    {
                        return Err("Invalid Java URL".into());
                    }
                    let source = CONTEXT.with(|c| c.borrow().source.clone());
                    if !engine::fixed_url_allowed(&source, &url) {
                        return Err(crate::localization::tr("此请求无法安全切换固定站点，请使用自动模式").into());
                    }
                    let mut request = match arg(1) {
                        "GET" => engine::source_client(&source)?.get(url),
                        "POST" => {
                            let body = base64::engine::general_purpose::STANDARD
                                .decode(arg(3))
                                .map_err(|e| e.to_string())?;
                            engine::source_client(&source)?.post(url).body(body)
                        }
                        _ => return Err("Invalid Java HTTP method".into()),
                    };
                    for (key, value) in args[2].as_object().ok_or("Invalid Java HTTP headers")? {
                        if ![
                            "host",
                            "content-length",
                            "transfer-encoding",
                            "accept-encoding",
                        ]
                        .contains(&key.to_ascii_lowercase().as_str())
                        {
                            request = request
                                .header(key.as_str(), value.as_str().ok_or("Invalid header")?);
                        }
                    }
                    let response = request.send().map_err(|e| e.to_string())?;
                    let status = response.status().as_u16();
                    let limit = 1024 * 1024;
                    let data = engine::unpack_response(engine::limited(response, limit)?, limit)?;
                    Ok(
                        json!({"status":status,"body":base64::engine::general_purpose::STANDARD.encode(data)}),
                    )
                }
                "ajax" => {
                    let previous = CONTEXT.with(|context| context.borrow().clone());
                    let response = engine::fetch_file(
                        &context.source,
                        arg(0),
                        &context.base,
                        "",
                        1,
                        8 * 1024 * 1024,
                    );
                    CONTEXT.with(|context| *context.borrow_mut() = previous);
                    let (data, _, content_type, _) = response?;
                    Ok(Value::String(engine::decode_response(
                        &data,
                        &content_type,
                    )?))
                }
                "getString" | "getStringList" => {
                    let values = if engine::field(rpc, "method") == "getStringList"
                        && args[1].as_bool() != Some(true)
                        && super::xpath::is_rule(arg(0))
                    {
                        super::xpath::select(&document, arg(0), true)?
                    } else {
                        engine::extract(&document, arg(0))?
                    };
                    let values = if args[1].as_bool() == Some(true) {
                        values
                            .iter()
                            .map(|v| engine::absolute(&context.base, v))
                            .collect::<Result<Vec<_>, _>>()?
                    } else {
                        values
                    };
                    Ok(if engine::field(rpc, "method") == "getStringList" {
                        json!(values)
                    } else {
                        Value::String(values.join("\n"))
                    })
                }
                "jsoupSelect" => {
                    let doc = scraper::Html::parse_document(arg(0));
                    let selector =
                        scraper::Selector::parse(arg(1)).map_err(|_| "Invalid CSS selector")?;
                    let mut rows = Vec::new();
                    let mut size = 0;
                    for el in doc.select(&selector) {
                        let text = engine::plain(el);
                        let attrs = el
                            .value()
                            .attrs()
                            .collect::<std::collections::HashMap<_, _>>();
                        size += text.len()
                            + attrs.iter().map(|(k, v)| k.len() + v.len()).sum::<usize>();
                        if rows.len() >= 20000 || size > 2 * 1024 * 1024 {
                            return Err("Jsoup result too large".into());
                        }
                        rows.push(json!({"text":text,"attrs":attrs}));
                    }
                    Ok(Value::Array(rows))
                }
                "getElements" => Ok(json!(engine::extract_elements(&document, arg(0))?)),
                "setContent" => {
                    document = arg(0).into();
                    Ok(Value::Null)
                }
                "base64Decode" => Ok(Value::String(engine::decode(
                    &base64::engine::general_purpose::STANDARD
                        .decode(arg(0))
                        .map_err(|e| e.to_string())?,
                )?)),
                "base64Encode" => Ok(Value::String(
                    base64::engine::general_purpose::STANDARD.encode(arg(0)),
                )),
                // No cookie jar exists yet: clearing an empty jar is a no-op.
                "removeCookie" => Ok(Value::Null),
                method => Err(format!("暂不支持脚本接口: {method}")),
            })();
            let reply = match reply {
                Ok(value) => json!({"value":value}),
                Err(error) => json!({"error":error}),
            };
            serde_json::to_writer(&mut stdin, &reply).map_err(|e| e.to_string())?;
            stdin.write_all(b"\n").map_err(|e| e.to_string())?;
        }
    })();
    CONTEXT.with(|c| c.borrow_mut().depth -= 1);
    let _ = child.kill();
    let _ = child.wait();
    outcome
}
