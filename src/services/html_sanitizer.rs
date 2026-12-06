use std::collections::{HashMap, HashSet};

use ammonia::{Builder, UrlRelative};

pub fn sanitize_question_html(raw: &str) -> String {
    let allowed_tags = HashSet::from([
        "p",
        "br",
        "strong",
        "b",
        "em",
        "i",
        "u",
        "sub",
        "sup",
        "ol",
        "ul",
        "li",
        "table",
        "thead",
        "tbody",
        "tr",
        "td",
        "th",
        "blockquote",
        "span",
        "div",
        "img",
        "code",
        "pre",
        "hr",
    ]);

    let mut builder = Builder::empty();
    builder
        .tags(allowed_tags)
        .generic_attributes(HashSet::from(["dir", "class"]))
        .tag_attributes(HashMap::from([
            ("img", HashSet::from(["src", "alt", "width", "height"])),
            ("td", HashSet::from(["colspan", "rowspan"])),
            ("th", HashSet::from(["colspan", "rowspan"])),
        ]))
        .url_schemes(HashSet::from(["http", "https"]))
        .url_relative(UrlRelative::PassThrough)
        .link_rel(Some("noopener noreferrer"));

    builder.clean(raw).to_string()
}
