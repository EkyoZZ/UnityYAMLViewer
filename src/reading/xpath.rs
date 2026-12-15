//! XPath 1.0 over an HTML5-normalized document; independent of Legado's JVM code.
use scraper::{ElementRef, Html};
use std::collections::HashMap;

pub(super) fn is_rule(rule: &str) -> bool {
    let rule = rule.trim();
    rule.to_ascii_lowercase().starts_with("@xpath:")
        || rule.starts_with('/')
        || rule.starts_with(".//")
}
fn escape(value: &str) -> String {
    value
        .chars()
        .filter(|c| matches!(*c, '\n' | '\r' | '\t') || *c >= ' ')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn xml<'a>(
    element: ElementRef<'a>,
    result: &mut String,
    originals: &mut HashMap<String, ElementRef<'a>>,
    depth: usize,
) -> Result<(), String> {
    if depth > 256 || originals.len() > 100000 || result.len() > 32 * 1024 * 1024 {
        return Err("XPath文档超出解析上限".into());
    }
    let tag = element.value().name();
    if !tag
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return Ok(());
    }
    let id = originals.len().to_string();
    originals.insert(id.clone(), element);
    result.push_str(&format!("<{tag} _uy_xpath_id=\"{id}\""));
    for (name, value) in element.value().attrs() {
        if name != "_uy_xpath_id"
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            result.push_str(&format!(" {name}=\"{}\"", escape(value)));
        }
    }
    result.push('>');
    for child in element.children() {
        if let Some(child) = ElementRef::wrap(child) {
            xml(child, result, originals, depth + 1)?;
        } else if let Some(text) = child.value().as_text() {
            result.push_str(&escape(text));
        }
    }
    result.push_str(&format!("</{tag}>"));
    Ok(())
}
pub(super) fn select(html: &str, rule: &str, elements: bool) -> Result<Vec<String>, String> {
    if html.len() > 8 * 1024 * 1024 {
        return Err("XPath输入过大".into());
    }
    let mut rule = rule.trim();
    if rule.to_ascii_lowercase().starts_with("@xpath:") {
        rule = rule[7..].trim();
    }
    if rule.starts_with(".//") {
        rule = &rule[1..];
    }
    let doc = Html::parse_document(html);
    let mut normalized = String::new();
    let mut originals = HashMap::new();
    xml(doc.root_element(), &mut normalized, &mut originals, 0)?;
    let package =
        sxd_document::parser::parse(&normalized).map_err(|e| format!("XPath文档解析失败: {e}"))?;
    let doc = package.as_document();
    let value = sxd_xpath::evaluate_xpath(&doc, rule).map_err(|e| format!("XPath规则错误: {e}"))?;
    match value {
        sxd_xpath::Value::Nodeset(nodes) => {
            if nodes.size() > 20000 {
                return Err("XPath结果过多".into());
            }
            let result: Vec<String> = nodes
                .document_order()
                .iter()
                .map(|node| {
                    if elements {
                        if let Some(element) = node.element() {
                            if let Some(html) = element
                                .attribute_value("_uy_xpath_id")
                                .and_then(|id| originals.get(id))
                            {
                                return html.html();
                            }
                        }
                    }
                    node.string_value()
                })
                .collect();
            if result.iter().map(String::len).sum::<usize>() > 32 * 1024 * 1024 {
                return Err("XPath结果过大".into());
            }
            Ok(result)
        }
        value => Ok(vec![value.string()]),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_xpath_predicates_attributes_and_text() {
        let html = "<ul><li class='book'><a href='/a'>甲 &amp; 乙</a><li><a href='/b'>丙</a></ul>";
        assert_eq!(
            select(html, "//li[@class='book']/a/@href", false).unwrap(),
            ["/a"]
        );
        assert_eq!(select(html, "//li[2]/a/text()", false).unwrap(), ["丙"]);
        assert!(select(html, "//li[1]", true).unwrap()[0].contains("href=\"/a\""));
    }
}
