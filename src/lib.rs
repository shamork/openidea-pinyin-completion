use openidea_plugin::providers::{
    CompletionItem, CompletionKind, CompletionList, Document, Providers,
};
use openidea_plugin::{Error, Invocation, Plugin, Position, Range, register_plugin, text};
use pinyin::ToPinyin;
use std::collections::HashSet;
use unicode_ident::{is_xid_continue, is_xid_start};

#[derive(Default)]
struct Pinyin;
impl Plugin for Pinyin {
    fn run_command(
        &mut self,
        id: &str,
        _: &Invocation,
        _: Option<&str>,
    ) -> Result<Option<String>, Error> {
        Err(Error::NotFound(id.into()))
    }
}

fn spell(name: &str) -> Option<(String, String)> {
    let mut full = String::new();
    let mut short = String::new();
    let mut chinese = false;
    for c in name.chars() {
        if let Some(py) = c.to_pinyin() {
            chinese = true;
            full.push_str(py.plain());
            short.push(py.plain().chars().next()?);
        } else {
            full.push(c.to_ascii_lowercase());
            short.push(c.to_ascii_lowercase());
        }
    }
    chinese.then_some((full, short))
}

impl Providers for Pinyin {
    fn completion_list(&mut self, doc: &Document, at: Position, _: Option<&str>) -> CompletionList {
        let mut result = CompletionList {
            items: vec![],
            incomplete: true,
        };
        let Some(end) = text::offset(&doc.text, at) else {
            return result;
        };
        let prefix = doc.text[..end]
            .rsplit(|c| !is_xid_continue(c))
            .next()
            .unwrap_or("");
        if prefix.is_empty() || !prefix.is_ascii() || !prefix.as_bytes()[0].is_ascii_alphabetic() {
            return result;
        }
        let query = prefix.to_ascii_lowercase();
        let start = Position::new(at.line, at.character.saturating_sub(prefix.len() as u32));
        let mut seen = HashSet::new();
        for word in doc.text.split(|c| !is_xid_continue(c)) {
            if word.is_ascii()
                || word.len() > 384
                || !word.starts_with(|c| c == '_' || is_xid_start(c))
                || !seen.insert(word)
            {
                continue;
            }
            let Some((full, short)) = spell(word) else {
                continue;
            };
            let key = if short.starts_with(&query) {
                &short
            } else if full.starts_with(&query) {
                &full
            } else {
                continue;
            };
            let mut item = CompletionItem::new(word, CompletionKind::Variable);
            item.replace = Some(Range::new(start, at));
            item.filter_text = Some(key.clone());
            item.detail = Some(format!("拼音 · {full} / {short}"));
            result.items.push(item);
            if result.items.len() == 100 {
                break;
            }
        }
        result
            .items
            .sort_by_key(|i| i.filter_text.as_ref().map(String::len));
        result
    }
}
register_plugin!(Pinyin, providers, completion_list);

#[cfg(test)]
mod tests {
    use super::*;
    fn complete(line: &str) -> Vec<CompletionItem> {
        let doc = Document {
            text: format!("var 订单金额=0; 订单金额++; var 查询ID=1;\n{line}"),
            ..Default::default()
        };
        Pinyin
            .completion_list(
                &doc,
                Position::new(1, line.encode_utf16().count() as u32),
                None,
            )
            .items
    }
    #[test]
    fn initials_and_full_spelling_insert_original_once() {
        for q in ["ddje", "DingDanJinE", "dingd"] {
            let items = complete(q);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].insert_text, "订单金额");
            assert!(
                items[0]
                    .filter_text
                    .as_ref()
                    .unwrap()
                    .starts_with(&q.to_lowercase())
            );
        }
    }
    #[test]
    fn utf16_replacement_mixed_names_and_no_match() {
        let items = complete("𠮷.cxid");
        assert_eq!(items[0].insert_text, "查询ID");
        assert_eq!(
            items[0].replace,
            Some(Range::new(Position::new(1, 3), Position::new(1, 7)))
        );
        assert!(complete("obj.").is_empty());
        assert!(complete("zzzz").is_empty());
    }
}
