//! Title-only relevance. Site order and network timing never affect this score.
use super::super::clean_source_text;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Score(u8, usize, usize);
pub(super) struct Query {
    text: String,
    terms: Vec<String>,
    chars: Vec<char>,
}
fn normalize(text: &str) -> String {
    clean_source_text(text)
        .chars()
        .map(|c| {
            if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else {
                c
            }
        })
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
impl Query {
    pub fn new(text: &str) -> Self {
        let terms = clean_source_text(text)
            .split_whitespace()
            .map(normalize)
            .filter(|term| !term.is_empty())
            .collect();
        let text = normalize(text);
        let chars = text.chars().collect();
        Self { text, terms, chars }
    }
    pub fn score(&self, title: &str) -> Option<Score> {
        if self.chars.is_empty() {
            return None;
        }
        let title = normalize(title);
        let length = title.chars().count();
        if length == 0 {
            return None;
        }
        let compactness = self.chars.len().min(length) * 1000 / self.chars.len().max(length);
        if title == self.text {
            return Some(Score(4, 1000, 1000));
        }
        if title.contains(&self.text) {
            return Some(Score(3, 1000, compactness));
        }
        if self.terms.len() > 1 && self.terms.iter().all(|term| title.contains(term)) {
            return Some(Score(2, 1000, compactness));
        }
        // Two-character queries must match both characters; one-character queries only
        // reach the exact/contains branches. Three or more characters allow small typos.
        if self.chars.len() < 3 || self.chars.len() > 64 || length > 256 {
            return None;
        }
        let allowed = self.chars.len().div_ceil(4).min(3);
        let distance = substring_distance(&self.chars, &title.chars().collect::<Vec<_>>());
        (distance <= allowed).then_some(Score(
            1,
            1000 - distance * 1000 / self.chars.len(),
            compactness,
        ))
    }
}
fn substring_distance(query: &[char], title: &[char]) -> usize {
    let mut previous: Vec<_> = (0..=query.len()).collect();
    let mut next = vec![0; query.len() + 1];
    let mut best = query.len();
    for &c in title {
        next[0] = 0;
        for i in 1..=query.len() {
            next[i] = (previous[i] + 1)
                .min(next[i - 1] + 1)
                .min(previous[i - 1] + usize::from(query[i - 1] != c));
        }
        best = best.min(next[query.len()]);
        std::mem::swap(&mut previous, &mut next);
    }
    best
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_contains_terms_and_typo_have_descending_priority() {
        let q = Query::new("庆余年");
        assert!(q.score("庆余年") > q.score("庆余年第二季"));
        assert!(q.score("庆余年第二季") > q.score("庆鱼年"));
        assert!(q.score("庆鱼年").is_some());
        let q = Query::new("星球 大战");
        assert!(q.score("星球大战") > q.score("大战：星球篇"));
        assert!(q.score("大战：星球篇").is_some());
    }
    #[test]
    fn incidental_single_character_matches_are_rejected_but_single_letter_queries_work() {
        let q = Query::new("我的神级选择");
        for title in ["我的天", "选择题", "大神", "我", "的"] {
            assert!(q.score(title).is_none(), "{title}");
        }
        assert!(q.score("我的神级选泽").is_some());
        assert!(Query::new("我").score("我的天").is_some());
        assert!(Query::new("选择").score("天选之人").is_none());
    }
    #[test]
    fn case_width_punctuation_and_source_markup_do_not_lower_exact_matches() {
        assert_eq!(
            Query::new("ＡＢＣ：庆余年").score("<b>abc</b> 庆余年"),
            Some(Score(4, 1000, 1000))
        );
        assert!(Query::new(" !!! ").score("anything").is_none());
    }
}
