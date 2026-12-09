//! Reading Cairn's own stylesheet for the CSS tests: every style rule with its
//! selector, declarations and the at-rule it sits in.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    dead_code,
    reason = "a test helper: walks CSS text by byte offsets it finds itself; each test uses part of it"
)]

/// Cairn's own sheet.
pub(crate) const CSS: &str = include_str!("../../assets/main.css");

/// One style rule.
#[derive(Debug, Clone)]
pub(crate) struct Rule {
    /// The selector list, whitespace collapsed.
    pub(crate) selector: String,
    /// The declarations.
    pub(crate) body: String,
    /// The at-rule it sits in, if any (`@supports not (...)`), collapsed.
    pub(crate) within: Option<String>,
}

/// `css` without its comments, the same length so offsets still line up.
fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("*/")
            .map_or(rest.len(), |e| start + e + 2);
        out.extend(
            rest[start..end]
                .chars()
                .map(|c| if c == '\n' { '\n' } else { ' ' }),
        );
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every style rule in Cairn's sheet.
pub(crate) fn rules() -> Vec<Rule> {
    let css = without_comments(CSS);
    let mut out = Vec::new();
    let mut heads: Vec<String> = Vec::new();
    let mut start = 0;
    for (at, c) in css.char_indices() {
        match c {
            '{' => {
                heads.push(css[start..at].trim().to_owned());
                start = at + 1;
            }
            '}' => {
                if let Some(head) = heads.pop()
                    && !head.starts_with('@')
                {
                    out.push(Rule {
                        selector: collapse(&head),
                        body: css[start..at].to_owned(),
                        within: heads
                            .iter()
                            .rev()
                            .find(|h| h.starts_with('@'))
                            .map(|h| collapse(h)),
                    });
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    out
}

/// The value `body` gives `property`, whitespace collapsed, if it sets it.
pub(crate) fn value(body: &str, property: &str) -> Option<String> {
    body.split(';').find_map(|decl| {
        let (name, value) = decl.split_once(':')?;
        (name.trim() == property).then(|| collapse(value))
    })
}

/// The first rule whose selector is exactly `selector`.
pub(crate) fn rule(selector: &str) -> Option<Rule> {
    rules().into_iter().find(|r| r.selector == selector)
}
