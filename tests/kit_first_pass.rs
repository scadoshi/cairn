//! The Cairn first pass, held by the source: every clickable is a kit button or key, no line
//! but the one between Home's counters, no control sized or cornered by hand, and no local copy
//! of a kit component.
//!
//! The four checks were the pass's work list and now hold it at zero: a new failure is a new
//! local copy, or a decided exception that belongs in [`NAMED_ALLOWS`].

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test guard: walks source text by byte offsets it finds itself"
)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{Rule, rules, value};

/// The one line Scotty allows (2026-12-19): between counters on Home. The Home lead wraps the
/// counters in `.counter-list`; no other rule may draw a line.
const HOME_COUNTER_DIVIDER: &str = ".counter-list > .item + .item";

/// Rules that draw a border but no rule across the page, each with why. An entry that no longer
/// draws a border fails, so the list only shrinks.
const NOT_A_RULE: [(&str, &str); 1] = [(".pulse-ring", "the Pulse goal celebration's ring")];

/// Classes of the kit's own buttons and keys. A clickable carries one of them.
const KIT_CLICKABLE: [&str; 15] = [
    "btn",
    "btn-xs",
    "btn-action",
    "chip",
    "info-button",
    "menu-row",
    "menu-square",
    "page-header-corner",
    "sheet-close",
    "hint-close",
    "stepper-btn",
    "alert-dialog-cancel",
    "alert-dialog-action",
    "alert-dialog-action-neutral",
    "alert-dialog-action-danger",
];

/// The kit's controls that Cairn's sheet may place but not repaint.
const KIT_CONTROL: [&str; 12] = [
    "btn",
    "btn-action",
    "btn-icon",
    "chip",
    "stat-chip",
    "action-dock-btn",
    "menu-row",
    "menu-square",
    "info-button",
    "page-header-corner",
    "sheet-close",
    "hint-key",
];

/// Properties that size or corner a control. The kit's scale sets them.
const SIZE_PROPS: [&str; 17] = [
    "width",
    "height",
    "min-width",
    "min-height",
    "max-width",
    "max-height",
    "border-radius",
    "--sq",
    "font-size",
    "padding",
    "padding-left",
    "padding-right",
    "padding-top",
    "padding-bottom",
    "padding-inline",
    "padding-block",
    "--dock-button-size",
];

/// Rules that size something other than a control's box, each with why. An entry that no longer
/// matches a control fails, so the list only shrinks.
const NOT_A_CONTROL_SIZE: [(&str, &str); 1] = [(
    ":is(button, [role=\"button\"]):not(.chip)::after",
    "the 44px touch target around every control",
)];

/// Properties that paint a control: the kit's fill, shadow and corner.
const PAINT_PROPS: [&str; 6] = [
    "background",
    "background-color",
    "box-shadow",
    "border-radius",
    "corner-shape",
    "filter",
];

/// HTML tags an rsx element can open with.
const TAGS: [&str; 27] = [
    "a", "article", "button", "div", "footer", "form", "h1", "h2", "h3", "h4", "header", "hr",
    "img", "input", "label", "li", "main", "nav", "ol", "p", "pre", "section", "span", "table",
    "td", "tr", "ul",
];

/// Guard entries decided as kept, each with why and the cairn/decisions.md line it rests on:
/// (check, the exact item as the check reports it with its source line number dropped, reason,
/// decision). An entry matches only that item, and one that no longer matches anything fails, so
/// a new failure can't hide behind it and the list only shrinks.
const NAMED_ALLOWS: [(&str, &str, &str, &str); 7] = [
    (
        LINES,
        "assets/main.css .feed > .quote { border-block: 1px solid var(--rule) }",
        "Home's lines over and under the quote, between the totals and the counters",
        "Scotty, 2026-12-21: a horizontal rule between the top counter and the quote, and between the quote and the top dashboard",
    ),
    (
        LINES,
        "assets/main.css .bar:has(> .page-header) { border-bottom: 1px solid var(--border-primary) }",
        "the full-bleed line under an inner screen's header, as zwipe's",
        "Scotty, 2026-12-21: inner screens keep the header like zwipe's, with a horizontal rule and the title centered",
    ),
    (
        CLICKABLES,
        "src/lib/inbound/ui/screens/home.rs <pre class=\"logo\">",
        "Home logo's hidden tap replays its animation",
        "X4 DECIDED (Scotty, 2026-12-20): the logo keeps its hidden tap",
    ),
    (
        LOCAL_COPIES,
        "src/lib/inbound/ui/components/navigation/home_header.rs <header> of its own (the kit's PageHeader)",
        "Cairn Home's own brand header, like zwipe's Home",
        "Home header (H01), composer 2026-12-20",
    ),
    (
        HAND_SIZES,
        "assets/main.css .hero .logo { font-size: 7.5px } (.logo)",
        "the logo is brand art, not a control",
        "Guard exceptions (composer, for Scotty's look; 2026-12-20): the logo's 3 size rules",
    ),
    (
        HAND_SIZES,
        "assets/main.css .logo { font-size: clamp(0.5rem, 2.5vw, 1.4rem) } (.logo)",
        "the logo is brand art, not a control",
        "Guard exceptions (composer, for Scotty's look; 2026-12-20): the logo's 3 size rules",
    ),
    (
        HAND_SIZES,
        "assets/main.css .logo { padding: 1rem } (.logo)",
        "the logo is brand art, not a control",
        "Guard exceptions (composer, for Scotty's look; 2026-12-20): the logo's 3 size rules",
    ),
];

/// The checks a [`NAMED_ALLOWS`] entry names.
const CLICKABLES: &str = "clickables";
const HAND_SIZES: &str = "hand sizes";
const LINES: &str = "lines";
const LOCAL_COPIES: &str = "local copies";

/// A reported item with its `path.rs:line` cut to `path.rs`, as [`NAMED_ALLOWS`] names it.
fn without_line(item: &str) -> String {
    let Some(at) = item.find(".rs:") else {
        return item.to_owned();
    };
    let digits = item[at + 4..]
        .chars()
        .take_while(char::is_ascii_digit)
        .count();
    format!("{}{}", &item[..at + 3], &item[at + 4 + digits..])
}

/// `found` less the items `check`'s named allows keep, plus each of its allows that matched
/// nothing.
fn unallowed(check: &str, found: Vec<String>) -> Vec<String> {
    let allows: Vec<&str> = NAMED_ALLOWS
        .iter()
        .filter(|(c, ..)| *c == check)
        .map(|(_, item, ..)| *item)
        .collect();
    let mut used = Vec::new();
    let mut left: Vec<String> = found
        .into_iter()
        .filter(|f| {
            let item = without_line(f);
            let hit = allows.iter().any(|a| *a == item);
            if hit {
                used.push(item);
            }
            !hit
        })
        .collect();
    for stale in allows.iter().filter(|a| !used.iter().any(|u| u == *a)) {
        left.push(format!(
            "{stale} is a named allow for {check} but is not reported now: drop it from NAMED_ALLOWS"
        ));
    }
    left
}

/// A source file with its code split from its strings and comments.
struct Source {
    path: String,
    text: String,
    /// The text with every comment and every string's contents blanked to spaces, so braces and
    /// names in it are code. Byte offsets match `text`.
    code: String,
    /// The byte range of each string literal's contents.
    strings: Vec<(usize, usize)>,
}

impl Source {
    fn line(&self, at: usize) -> usize {
        self.text[..at].matches('\n').count() + 1
    }

    /// The words of every string literal between `from` and `to`, format holes dropped.
    fn words(&self, from: usize, to: usize) -> Vec<String> {
        self.strings
            .iter()
            .filter(|(s, e)| *s >= from && *e <= to)
            .flat_map(|(s, e)| {
                self.text[*s..*e]
                    .split_whitespace()
                    .filter(|w| !w.contains('{'))
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// Splits `text` into code and strings: comments and string contents become spaces in the code.
/// Raw strings, byte strings and char literals are told apart from lifetimes.
fn split(text: &str) -> (String, Vec<(usize, usize)>) {
    let b = text.as_bytes();
    let mut code = b.to_vec();
    let mut strings = Vec::new();
    let mut i = 0;
    let blank = |code: &mut Vec<u8>, from: usize, to: usize| {
        for c in code.iter_mut().take(to).skip(from) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        let rest = &b[i..];
        if rest.starts_with(b"//") {
            let end = rest
                .iter()
                .position(|c| *c == b'\n')
                .map_or(b.len(), |e| i + e);
            blank(&mut code, i, end);
            i = end;
        } else if rest.starts_with(b"/*") {
            let end = text[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
            blank(&mut code, i, end);
            i = end;
        } else if (rest.starts_with(b"r\"") || rest.starts_with(b"r#"))
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric() && b[i - 1] != b'_')
        {
            let hashes = rest[1..].iter().take_while(|c| **c == b'#').count();
            if rest.get(1 + hashes) != Some(&b'"') {
                i += 1;
                continue;
            }
            let open = i + 2 + hashes;
            let close = format!("\"{}", "#".repeat(hashes));
            let end = text[open..].find(&close).map_or(b.len(), |e| open + e);
            blank(&mut code, open, end);
            strings.push((open, end));
            i = end + close.len();
        } else if rest[0] == b'"' {
            let open = i + 1;
            let mut j = open;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let end = j.min(b.len());
            blank(&mut code, open, end);
            strings.push((open, end));
            i = end + 1;
        } else if rest[0] == b'\'' {
            // A char literal is ' then one char or an escape then '; anything else is a lifetime.
            let len = if rest.get(1) == Some(&b'\\') {
                rest[2..].iter().position(|c| *c == b'\'').map(|p| p + 3)
            } else {
                text[i + 1..]
                    .chars()
                    .next()
                    .map(char::len_utf8)
                    .filter(|n| rest.get(1 + n) == Some(&b'\''))
                    .map(|n| n + 2)
            };
            match len {
                Some(n) => {
                    blank(&mut code, i + 1, i + n - 1);
                    i += n;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    (String::from_utf8_lossy(&code).into_owned(), strings)
}

/// Every Rust file of the UI, its `#[cfg(test)] mod` cut off.
fn ui_sources() -> Vec<Source> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib/inbound/ui");
    let mut files = Vec::new();
    collect(&root, &mut files);
    assert!(
        !files.is_empty(),
        "no UI sources under {}: the guard would pass on nothing",
        root.display()
    );
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let full = fs::read_to_string(&path).expect("a UI source reads");
            let text = full
                .find("\n#[cfg(test)]\nmod ")
                .map_or(full.as_str(), |at| &full[..at])
                .to_owned();
            let (code, strings) = split(&text);
            let path = path
                .strip_prefix(env!("CARGO_MANIFEST_DIR"))
                .unwrap_or(&path)
                .display()
                .to_string();
            Source {
                path,
                text,
                code,
                strings,
            }
        })
        .collect()
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("the UI folder reads").flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// One rsx element: its tag, where its `{` sits, and its own attributes (not its children's).
struct Element {
    tag: String,
    open: usize,
    attrs: Vec<(String, usize, usize)>,
}

impl Element {
    fn attr(&self, name: &str) -> Option<(usize, usize)> {
        self.attrs
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, s, e)| (*s, *e))
    }
}

/// The byte just past the `}` that closes the `{` at `open`.
fn close_of(code: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    for (at, c) in code.iter().enumerate().skip(open) {
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
    }
    code.len()
}

/// Every rsx element in `src`: a tag name followed by `{`, standing where an element can.
fn elements(src: &Source) -> Vec<Element> {
    let code = src.code.as_bytes();
    let mut out = Vec::new();
    for (open, _) in src.code.match_indices('{') {
        let head = src.code[..open].trim_end();
        let start = head
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(0, |p| p + 1);
        let tag = &head[start..];
        if !TAGS.contains(&tag) {
            continue;
        }
        let before = head[..start].trim_end();
        if !(before.is_empty()
            || before.ends_with('{')
            || before.ends_with('}')
            || before.ends_with(',')
            || before.ends_with(')')
            || before.ends_with('"'))
        {
            continue;
        }
        let end = close_of(code, open);
        out.push(Element {
            tag: tag.to_owned(),
            open,
            attrs: attrs(&src.code, open + 1, end.saturating_sub(1)),
        });
    }
    out
}

/// The `name: value` pairs at the top level of an element's body.
fn attrs(code: &str, from: usize, to: usize) -> Vec<(String, usize, usize)> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut at = from;
    while at < to {
        match b[at] {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            b':' if depth == 0 && b.get(at + 1) != Some(&b':') && b[at - 1] != b':' => {
                let head = code[from..at].trim_end();
                let start = head
                    .rfind(|c: char| {
                        !(c.is_ascii_alphanumeric() || c == '_' || c == '"' || c == '-')
                    })
                    .map_or(0, |p| p + 1);
                let name = head[start..].trim_matches('"').to_owned();
                let mut d = 0i32;
                let mut end = at + 1;
                while end < to {
                    match b[end] {
                        b'{' | b'(' | b'[' => d += 1,
                        b'}' | b')' | b']' => d -= 1,
                        b',' if d == 0 => break,
                        _ => {}
                    }
                    end += 1;
                }
                out.push((name, at + 1, end));
                at = end;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    out
}

/// The classes an element can wear, each once (both arms of a `class: if`).
fn classes(src: &Source, el: &Element) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some((from, to)) = el.attr("class") else {
        return out;
    };
    for word in src.words(from, to) {
        if !out.contains(&word) {
            out.push(word);
        }
    }
    out
}

fn clickable(src: &Source, el: &Element) -> bool {
    el.tag == "button"
        || el.attr("onclick").is_some()
        || el
            .attr("role")
            .is_some_and(|(s, e)| src.words(s, e).iter().any(|w| w == "button"))
}

/// Whether `selector` names the class `class` (as `.class`, not as part of a longer name).
fn names_class(selector: &str, class: &str) -> bool {
    let needle = format!(".{class}");
    selector.match_indices(&needle).any(|(at, _)| {
        selector[at + needle.len()..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    })
}

/// A length typed by hand (a nonzero px, rem or em figure) in a declaration's value.
fn has_literal_length(value: &str) -> bool {
    let b = value.as_bytes();
    value.match_indices(['p', 'r', 'e']).any(|(at, _)| {
        let unit = ["px", "rem", "em"]
            .iter()
            .find(|u| value[at..].starts_with(*u))
            .map(|u| u.len());
        let Some(unit) = unit else {
            return false;
        };
        let after = b.get(at + unit).copied();
        let digits: String = value[..at]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        !digits.is_empty()
            && digits.chars().any(|c| c.is_ascii_digit() && c != '0')
            && after.is_none_or(|c| !c.is_ascii_alphanumeric())
            // "rem" also ends in "em"; count it once.
            && !(value[..at].ends_with('r') && value[at..].starts_with("em"))
    })
}

/// The declarations of a rule as (property, value).
fn declarations(rule: &Rule) -> Vec<(String, String)> {
    rule.body
        .split(';')
        .filter_map(|d| {
            let (name, _) = d.split_once(':')?;
            let name = name.trim().to_owned();
            let value = value(&rule.body, &name)?;
            Some((name, value))
        })
        .collect()
}

fn draws_a_line(property: &str, value: &str) -> bool {
    let border = property.starts_with("border")
        && !matches!(
            property,
            "border-radius" | "border-collapse" | "border-spacing" | "border-color"
        )
        && ["solid", "dashed", "dotted", "double"]
            .iter()
            .any(|s| value.contains(s))
        && !value.contains("transparent");
    let shadow_line = property == "box-shadow" && value.contains("inset") && value.contains("1px");
    border || shadow_line
}

/// Every class a clickable or a hand-drawn button wears in Cairn's rsx, plus the kit's
/// controls. State and placement classes (`on`, `end`) are left out.
fn control_classes() -> Vec<String> {
    let mut controls: Vec<String> = KIT_CONTROL.iter().map(|c| (*c).to_owned()).collect();
    for src in ui_sources() {
        for el in elements(&src) {
            let class = classes(&src, &el);
            if clickable(&src, &el) || class.iter().any(|c| c == "fill") {
                controls.extend(class);
            }
        }
    }
    controls.retain(|c| !matches!(c.as_str(), "on" | "end" | "selected"));
    controls.sort();
    controls.dedup();
    controls
}

fn report(what: &str, rule: &str, found: &[String]) {
    assert!(
        found.is_empty(),
        "{} {what} ({rule}):\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn every_clickable_is_a_kit_button_or_key() {
    let mut found = Vec::new();
    for src in ui_sources() {
        for el in elements(&src) {
            if !clickable(&src, &el) {
                continue;
            }
            let class = classes(&src, &el);
            let kit =
                el.tag == "button" && class.iter().any(|c| KIT_CLICKABLE.contains(&c.as_str()));
            if !kit {
                found.push(format!(
                    "{}:{} <{} class=\"{}\">",
                    src.path,
                    src.line(el.open),
                    el.tag,
                    class.join(" ")
                ));
            }
        }
    }
    let found = unallowed(CLICKABLES, found);
    report(
        "clickables that are not a kit button or key",
        "use orangui's Button, IconButton, Chip, InfoButton, MenuRow or MenuSquare",
        &found,
    );
}

#[test]
fn no_line_but_the_one_between_home_s_counters() {
    let mut found = Vec::new();
    let mut unused: Vec<&str> = NOT_A_RULE.iter().map(|(s, _)| *s).collect();
    for rule in rules() {
        for (property, value) in declarations(&rule) {
            if !draws_a_line(&property, &value) {
                continue;
            }
            if rule.selector == HOME_COUNTER_DIVIDER {
                continue;
            }
            if let Some(at) = unused.iter().position(|s| *s == rule.selector) {
                unused.remove(at);
                continue;
            }
            if NOT_A_RULE.iter().any(|(s, _)| *s == rule.selector) {
                continue;
            }
            found.push(format!(
                "assets/main.css {} {{ {property}: {value} }}",
                rule.selector
            ));
        }
    }
    for src in ui_sources() {
        for el in elements(&src) {
            let styled = el
                .attr("style")
                .is_some_and(|(s, e)| src.words(s, e).join(" ").contains("border"));
            if el.tag == "hr" || styled {
                found.push(format!(
                    "{}:{} <{}> draws a line",
                    src.path,
                    src.line(el.open),
                    el.tag
                ));
            }
        }
    }
    for stale in unused {
        found.push(format!(
            "{stale} is listed in NOT_A_RULE but draws no border now: drop it from the list"
        ));
    }
    let found = unallowed(LINES, found);
    report(
        "lines outside Home's counter list",
        "Scotty 2026-12-19: lines only between counters on Home",
        &found,
    );
}

#[test]
fn no_control_is_sized_or_cornered_by_hand() {
    let controls = control_classes();
    let mut found = Vec::new();
    let mut unused: Vec<&str> = NOT_A_CONTROL_SIZE.iter().map(|(s, _)| *s).collect();
    for rule in rules() {
        let Some(control) = controls.iter().find(|c| names_class(&rule.selector, c)) else {
            continue;
        };
        if NOT_A_CONTROL_SIZE.iter().any(|(s, _)| *s == rule.selector) {
            unused.retain(|s| *s != rule.selector);
            continue;
        }
        for (property, value) in declarations(&rule) {
            if SIZE_PROPS.contains(&property.as_str()) && has_literal_length(&value) {
                found.push(format!(
                    "assets/main.css {} {{ {property}: {value} }} (.{control})",
                    rule.selector
                ));
            }
        }
    }
    for stale in unused {
        found.push(format!(
            "{stale} is listed in NOT_A_CONTROL_SIZE but sizes no control now: drop it from the list"
        ));
    }
    let found = unallowed(HAND_SIZES, found);
    report(
        "control sizes or corners typed by hand",
        "the kit's button scale sets them: --control-sm/md/lg and its icon, type and padding steps",
        &found,
    );
}

#[test]
fn cairn_keeps_no_local_copy_of_a_kit_component() {
    let mut found = Vec::new();
    for src in ui_sources() {
        // A component of Cairn's that draws a button itself copies one of the kit's.
        for (at, _) in src.code.match_indices("#[component]") {
            let Some(open) = src.code[at..].find('{').map(|o| at + o) else {
                continue;
            };
            let end = close_of(src.code.as_bytes(), open);
            let name = src.code[at..open]
                .split("fn ")
                .nth(1)
                .and_then(|s| s.split('(').next())
                .unwrap_or("?")
                .trim()
                .to_owned();
            let draws = elements(&src)
                .into_iter()
                .filter(|el| el.open > open && el.open < end && el.tag == "button")
                .count();
            if draws > 0 {
                found.push(format!(
                    "{}:{} fn {name} draws {draws} button(s) of its own",
                    src.path,
                    src.line(at)
                ));
            }
        }
        for el in elements(&src) {
            if el.tag == "header" {
                found.push(format!(
                    "{}:{} <header> of its own (the kit's PageHeader)",
                    src.path,
                    src.line(el.open)
                ));
            }
            let class = classes(&src, &el);
            if el.tag != "button" && class.iter().any(|c| c == "fill") {
                found.push(format!(
                    "{}:{} <{} class=\"{}\"> draws a button's look by hand (the kit's HintKey or a ghost)",
                    src.path,
                    src.line(el.open),
                    el.tag,
                    class.join(" ")
                ));
            }
        }
    }
    let local: Vec<String> = control_classes()
        .into_iter()
        .filter(|c| !KIT_CONTROL.contains(&c.as_str()) && !KIT_CLICKABLE.contains(&c.as_str()))
        .collect();
    for rule in rules() {
        let own = local.iter().find(|c| names_class(&rule.selector, c));
        let kit = KIT_CONTROL.iter().find(|c| names_class(&rule.selector, c));
        for (property, value) in declarations(&rule) {
            if let Some(own) = own
                && (PAINT_PROPS.contains(&property.as_str()) || property == "--sq")
            {
                found.push(format!(
                    "assets/main.css {} {{ {property}: {value} }}: paints Cairn's own .{own}, not a kit control",
                    rule.selector
                ));
            } else if let Some(kit) = kit
                && PAINT_PROPS.contains(&property.as_str())
            {
                found.push(format!(
                    "assets/main.css {} {{ {property}: {value} }}: repaints the kit's .{kit}",
                    rule.selector
                ));
            }
        }
    }
    let found = unallowed(LOCAL_COPIES, found);
    report(
        "local copies of kit components",
        "use orangui's component and its own look",
        &found,
    );
}

#[test]
fn the_splitter_tells_code_from_strings_and_comments() {
    let text = "let a = \"{x}\"; // {\n/* } */ let c = '{'; fn f<'a>() {} r#\"}\"#";
    let (code, strings) = split(text);
    assert_eq!(code.matches('{').count(), 1, "{code}");
    assert_eq!(code.matches('}').count(), 1, "{code}");
    assert_eq!(strings.len(), 2, "{strings:?}");
    assert_eq!(code.len(), text.len());
}

#[test]
fn the_guard_sees_a_planted_clickable_line_and_size() {
    let text = "rsx! { div { class: \"opens\", onclick: move |_| {}, span { \"x\" } } button { class: \"fill sq\", \"+1\" } p { \"Create \" span { class: \"key fill sq\" } } }".to_owned();
    let (code, strings) = split(&text);
    let src = Source {
        path: "plant.rs".to_owned(),
        text,
        code,
        strings,
    };
    let els = elements(&src);
    let tags: Vec<&str> = els.iter().map(|e| e.tag.as_str()).collect();
    assert_eq!(tags, ["div", "span", "button", "p", "span"]);
    assert!(clickable(&src, &els[0]) && !clickable(&src, &els[1]) && clickable(&src, &els[2]));
    assert_eq!(classes(&src, &els[2]), ["fill", "sq"]);
    assert!(draws_a_line("border-top", "1px solid var(--rule)"));
    assert!(!draws_a_line("border", "0"));
    assert!(has_literal_length("calc(10px * var(--corner-scale, 1))"));
    assert!(has_literal_length("1.5rem"));
    assert!(!has_literal_length("var(--control-md)"));
    assert!(!has_literal_length("0"));
    assert!(names_class(".steps > .fill", "fill") && !names_class(".fill-x", "fill"));
}
