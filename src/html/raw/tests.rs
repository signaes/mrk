use super::*;
use crate::html::div;
use crate::renderable::Renderable;

#[test]
fn raw_str_renders_without_escape() {
    let n = Raw::str("<b>bold</b>");
    assert_eq!(n.render(), "<b>bold</b>");
}

#[test]
fn raw_string_renders_without_escape() {
    let n = Raw::string("<i>italic</i>".to_string());
    assert_eq!(n.render(), "<i>italic</i>");
}

#[test]
fn raw_str_does_not_escape_special_chars() {
    assert_eq!(Raw::str("a & b < c").render(), "a & b < c");
}

#[test]
fn raw_str_in_tree() {
    let html = div()
        .set_children(vec!["safe".into(), Raw::str("<b>bold</b>")])
        .render();
    assert_eq!(html, "<div>safe<b>bold</b></div>");
}

#[test]
fn raw_string_mixes_with_text() {
    let html = div()
        .set_children(vec![
            Raw::str("<b>"),
            Raw::string("dynamic".to_string()),
            Raw::str("</b>"),
        ])
        .render();
    assert_eq!(html, "<div><b>dynamic</b></div>");
}
