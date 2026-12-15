//! Derived chapter boundaries. All persisted positions and files stay in source coordinates.
use super::library::{self, Record};
use crate::localization::tr;
use regex::Regex;
use std::{
    path::Path,
    sync::{
        LazyLock,
        atomic::{AtomicBool, Ordering},
    },
};

static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"第\s*[0-9零〇一二三四五六七八九十百千万两]+\s*[节節]\s*$").unwrap()
});
static HEADING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^第\s*([0-9零〇一二三四五六七八九十百千万两]{1,12})\s*章(?:[\s:：、.．]+[^。！？；]{1,48})?$").unwrap()
});
static CREDIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^《([^》]{1,100})》\s*作者\s*[:：]\s*(.{1,60})$").unwrap());

fn number(line: &str) -> Option<usize> {
    let captures = HEADING.captures(line)?;
    let s = &captures[1];
    if let Ok(n) = s.parse::<usize>() {
        return (1..=999999).contains(&n).then_some(n);
    }
    let mut sum = 0;
    let mut pending = None;
    let mut previous = 100000;
    for c in s.chars() {
        if let Some(d) = "零一二三四五六七八九"
            .chars()
            .position(|v| v == c)
            .or(match c {
                '〇' => Some(0),
                '两' => Some(2),
                _ => None,
            })
        {
            if pending.is_some_and(|n| n != 0) {
                return None;
            }
            pending = Some(d);
        } else {
            let unit = match c {
                '十' => 10,
                '百' => 100,
                '千' => 1000,
                '万' => 10000,
                _ => return None,
            };
            if unit >= previous {
                return None;
            }
            previous = unit;
            sum += pending.take().unwrap_or(1) * unit;
        }
    }
    Some(sum + pending.unwrap_or(0))
}
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|line| !line.is_empty())
}
#[derive(Default)]
pub(super) struct Front {
    pub author: String,
    pub intro: String,
    pub title: String,
    pub body: String,
}
pub(super) fn preview(record: &Record, text: &str) -> Option<Front> {
    if record.local || !SECTION.is_match(&record.chapters.first()?.title) {
        return None;
    }
    let mut iter = lines(text);
    let mut prefix = Vec::new();
    let title = loop {
        let line = iter.next()?;
        if number(line) == Some(1) {
            break line;
        }
        if prefix.len() >= 32 || number(line).is_some() {
            return None;
        }
        prefix.push(line);
    };
    let mut front = Front {
        title: title.into(),
        ..Default::default()
    };
    if !prefix.is_empty() {
        let caps = CREDIT.captures(prefix[0])?;
        if caps[1].trim() != record.book.title.trim() {
            return None;
        }
        front.author = caps[2].trim().into();
        if prefix.len() > 1 {
            let label = prefix[1];
            let rest = [
                "文案：",
                "文案:",
                "简介：",
                "简介:",
                "内容简介：",
                "内容简介:",
            ]
            .iter()
            .find_map(|s| label.strip_prefix(s))?;
            if prefix[2..].iter().any(|l| CREDIT.is_match(l)) {
                return None;
            }
            front.intro = std::iter::once(rest)
                .chain(prefix[2..].iter().copied())
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .into();
        }
    }
    front.body = iter
        .take_while(|line| number(line).is_none() && !CREDIT.is_match(line))
        .collect::<Vec<_>>()
        .join("\n");
    (!front.body.is_empty()).then_some(front)
}

struct Part {
    title: String,
    heading: bool,
    // Global nonempty line indices, excluding recognized headings.
    start: usize,
    end: usize,
}
pub(super) struct Index {
    offsets: Vec<usize>,
    parts: Vec<Part>,
    pub preface: String,
}
impl Index {
    pub fn len(&self) -> usize {
        self.parts.len()
    }
    pub fn title(&self, i: usize) -> &str {
        &self.parts[i].title
    }
    pub fn logical(&self, section: usize, line: usize) -> (usize, usize) {
        let section = section.min(self.offsets.len() - 2);
        let pos =
            self.offsets[section] + line.min(self.offsets[section + 1] - self.offsets[section] - 1);
        let i = self
            .parts
            .partition_point(|part| part.start <= pos || (part.start == pos + 1 && part.heading))
            .saturating_sub(1);
        (i, pos.saturating_sub(self.parts[i].start))
    }
    pub fn original(&self, i: usize, line: usize) -> (usize, usize) {
        let part = &self.parts[i];
        let pos = part.start.saturating_add(line).min(part.end - 1);
        let section = self.offsets.partition_point(|&n| n <= pos) - 1;
        (section, pos - self.offsets[section])
    }
    pub fn text(
        &self,
        root: &Path,
        record: &Record,
        i: usize,
        cancel: &AtomicBool,
    ) -> Result<String, String> {
        let part = &self.parts[i];
        let mut out = String::new();
        for section in self.original(i, 0).0..=self.original(i, part.end - part.start - 1).0 {
            if cancel.load(Ordering::Relaxed) {
                return Err(tr("任务已取消").into());
            }
            let body = library::body(root, record, section)?;
            let offset = self.offsets[section];
            if lines(&body).count() != self.offsets[section + 1] - offset {
                return Err(tr("缺少缓存章节").into());
            }
            for line in lines(&body)
                .take(part.end - offset)
                .skip(part.start.saturating_sub(offset))
            {
                out.push_str(line);
                out.push('\n');
            }
        }
        Ok(out)
    }
}

pub(super) fn build(root: &Path, record: &Record, cancel: &AtomicBool) -> Option<Index> {
    if record.local
        || record.chapters.is_empty()
        || !record.chapters.iter().all(|c| SECTION.is_match(&c.title))
    {
        return None;
    }
    // Avoid reading thousands of bodies while the book is still downloading.
    for i in (0..record.chapters.len()).rev() {
        if cancel.load(Ordering::Relaxed) || !library::chapter_path(root, record, i).ok()?.is_file()
        {
            return None;
        }
    }
    let mut offsets = vec![0];
    let mut marks = Vec::new();
    let mut data = String::new();
    let mut bytes = vec![0];
    for section in 0..record.chapters.len() {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let body = library::body(root, record, section).ok()?;
        if data.len() + body.len() > 128 * 1024 * 1024 {
            return None;
        }
        for line in lines(&body) {
            let n = number(line);
            let foreign = CREDIT
                .captures(line)
                .is_some_and(|c| c[1].trim() != record.book.title.trim());
            if n.is_some() || foreign {
                marks.push((bytes.len() - 1, section, n, line.to_owned()));
                if marks.len() > 20000 {
                    return None;
                }
            }
            data.push_str(line);
            data.push('\n');
            bytes.push(data.len());
            if bytes.len() > 4_000_000 {
                return None;
            }
        }
        offsets.push(bytes.len() - 1);
    }
    if marks.first()?.2 != Some(1) {
        return None;
    }
    let mut preface = data[..bytes[marks[0].0]].to_owned();
    let mut parts: Vec<Part> = Vec::new();
    // Never hide an unrecognized prologue from the reader.
    if !preface.is_empty() && preview(record, &data).is_none() {
        parts.push(Part {
            title: tr("前言").into(),
            heading: false,
            start: 0,
            end: marks[0].0,
        });
        preface.clear();
    }
    let mut expected = 1;
    let mut previous = None;
    let mut suspect = false;
    let mut anomalies = 0;
    let mut foreign_block = false;
    for (i, (at, section, n, title)) in marks.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let end = marks.get(i + 1).map_or(bytes.len() - 1, |m| m.0);
        let start = at + 1;
        if start == end && marks.get(i + 1).is_some_and(|m| m.3 == *title) {
            continue;
        }
        let body = &data[bytes[start]..bytes[end]];
        if body.is_empty() && n.is_some() {
            return None;
        }
        // Only collapse an adjacent, identical chapter with identical body.
        if let Some((last_title, last_body)) = previous {
            if last_title == title && last_body == body {
                continue;
            }
        }
        previous = Some((title, body));
        let next = marks.get(i + 1).and_then(|m| m.2);
        if n.is_none() {
            foreign_block = true
        }
        // A second copy of the expected number may be the real resumption
        // after an inserted book. Do not promote the earlier candidate.
        let ambiguous = foreign_block
            && *n == Some(expected)
            && marks[i + 1..].iter().any(|m| m.2 == Some(expected));
        if *n == Some(expected) && !ambiguous && (!suspect || next == Some(expected + 1)) {
            parts.push(Part {
                title: title.clone(),
                heading: true,
                start,
                end,
            });
            expected += 1;
            suspect = false;
            foreign_block = false;
        } else {
            // Keep anomalous material in place, never sort it into the main sequence.
            suspect = true;
            anomalies += 1;
            let label = format!("⚠ {} · {}", tr("原文"), record.chapters[*section].title);
            if let Some(last) = parts
                .last_mut()
                .filter(|p| p.title.starts_with('⚠') && p.end == *at)
            {
                last.end = end;
            } else {
                parts.push(Part {
                    title: label,
                    heading: false,
                    start: *at,
                    end,
                });
            }
        }
    }
    if expected < 3
        || anomalies > 16.max(expected / 4)
        || parts
            .iter()
            .any(|p| bytes[p.end] - bytes[p.start] > 2 * 1024 * 1024)
    {
        return None;
    }
    Some(Index {
        offsets,
        parts,
        preface,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reading::engine::{Book, Chapter};
    fn sample() -> Record {
        Record {
            id: library::id(b"regroup"),
            book: Book {
                title: "示例".into(),
                ..Default::default()
            },
            chapters: (1..=2)
                .map(|i| Chapter {
                    title: format!("示例 第{i}节"),
                    url: i.to_string(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
    #[test]
    fn preview_requires_matching_credit_and_keeps_only_first_chapter() {
        let record = sample();
        let text = "《示例》 作者：甲\n文案：\n说明\n第一章 开篇\n内容\n第2章 后续\n下一章";
        let front = preview(&record, text).unwrap();
        assert_eq!(front.author, "甲");
        assert_eq!(front.intro, "说明");
        assert_eq!(front.body, "内容");
        assert!(preview(&record, &text.replace("示例", "别书")).is_none());
        assert_eq!(number("第一千零二十章 标题"), Some(1020));
        assert_eq!(number("第一章讲的是故事。"), None);
    }
    #[test]
    fn spans_cache_boundaries_preserves_progress_and_isolates_foreign_text() {
        let root = std::env::temp_dir().join(format!(
            "reading-layout-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut record = sample();
        let flag = AtomicBool::new(false);
        let first = library::chapter_path(&root, &record, 0).unwrap();
        let second = library::chapter_path(&root, &record, 1).unwrap();
        library::write(
            &first,
            "《示例》 作者：甲\n简介：说明\n第1章 开始\n上半".as_bytes(),
        )
        .unwrap();
        assert!(build(&root, &record, &flag).is_none());
        let content = "下半\n第二章 继续\n乙\n第二章 继续\n乙\n《别书》作者：丙\n第1章 插入\n外来\n第3章 回归\n丙\n第4章 末尾\n丁";
        library::write(&second, content.as_bytes()).unwrap();
        let layout = build(&root, &record, &flag).unwrap();
        assert_eq!(layout.len(), 5);
        assert_eq!(
            layout.text(&root, &record, 0, &flag).unwrap(),
            "上半\n下半\n"
        );
        assert_eq!(layout.logical(1, 0), (0, 1));
        assert_eq!(layout.original(0, 1), (1, 0));
        assert_eq!(layout.logical(1, 2), (1, 0));
        assert!(layout.title(2).starts_with('⚠'));
        assert!(
            layout
                .text(&root, &record, 2, &flag)
                .unwrap()
                .contains("外来")
        );
        assert_eq!(layout.title(3), "第3章 回归");
        let dest = root.join("out.txt");
        library::export(&root, &record, &dest, &flag).unwrap();
        let text = std::fs::read_to_string(&dest).unwrap();
        assert_eq!(text.matches("第二章 继续").count(), 1);
        assert!(!text.contains("示例 第1节"));
        assert_eq!(library::body(&root, &record, 1).unwrap(), content);
        library::write(
            &second,
            "第2章 标题\n甲\n第2章 标题\n乙\n第3章 标题\n丙\n第4章 结尾\n丁".as_bytes(),
        )
        .unwrap();
        let layout = build(&root, &record, &flag).unwrap();
        assert!(layout.title(2).starts_with('⚠'));
        assert!(
            layout
                .text(&root, &record, 2, &flag)
                .unwrap()
                .contains("乙")
        );
        record.chapters[0].title = "第一章".into();
        assert!(build(&root, &record, &flag).is_none());
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(&second).unwrap();
        std::fs::remove_file(dest).unwrap();
        std::fs::remove_dir(second.parent().unwrap()).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
