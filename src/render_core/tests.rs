use super::*;
use crate::attributes::attr;
use crate::element::el;

#[test]
fn attribute_render_table() {
    let cases = [
        (attr("class").value("container"), "class=\"container\""),
        (attr("id").value("main"), "id=\"main\""),
        (attr("data-x").value("a&b"), "data-x=\"a&amp;b\""),
        (attr("disabled"), "disabled"),
        (attr("checked"), "checked"),
        (attr("title").value(""), "title=\"\""),
    ];

    for (input, expected) in cases {
        assert_eq!(input.render(), expected);
    }
}

#[test]
fn non_void_empty() {
    assert_eq!(el("div").render(), "<div></div>");
}

#[test]
fn non_void_with_text_child() {
    let html = el("p").set_children(vec!["Hello".into()]).render();
    assert_eq!(html, "<p>Hello</p>");
}

#[test]
fn non_void_with_attrs_and_children() {
    let html = el("a")
        .append_attrs(vec![attr("href").value("/")])
        .set_children(vec!["Home".into()])
        .render();
    assert_eq!(html, r#"<a href="/">Home</a>"#);
}

#[test]
fn nested_elements() {
    let html = el("div")
        .set_children(vec![el("strong").set_children(vec!["bold".into()]).into()])
        .render();
    assert_eq!(html, "<div><strong>bold</strong></div>");
}

#[test]
fn render_through_trait_objects() {
    let e = el("div");
    assert_eq!(e.render(), "<div></div>");

    let n: Node = el("div").into();
    assert_eq!(Renderable::render(&n), "<div></div>");

    let a = attr("href").value("/");
    assert_eq!(a.render(), "href=\"/\"");
}

#[test]
fn escapes_text_content() {
    let html = el("p").set_children(vec!["a < b & c".into()]).render();
    assert_eq!(html, "<p>a &lt; b &amp; c</p>");
}

#[test]
fn escapes_attribute_value_ampersand() {
    let a = attr("title").value("Tom & Jerry");
    assert_eq!(a.render(), "title=\"Tom &amp; Jerry\"");
}

#[test]
fn escapes_attribute_value_quotes() {
    let a = attr("title").value("she said \"hi\"");
    assert_eq!(a.render(), "title=\"she said &quot;hi&quot;\"");
}

#[test]
fn escapes_angle_brackets_in_text() {
    let n: Node = "<script>alert(1)</script>".into();
    assert_eq!(n.render(), "&lt;script&gt;alert(1)&lt;/script&gt;");
}

#[test]
fn does_not_double_escape() {
    let n: Node = "&lt;".into();
    assert_eq!(n.render(), "&amp;lt;");
}

#[test]
fn preserves_safe_text_and_unicode() {
    let n: Node = "héllo 世界".into();
    assert_eq!(n.render(), "héllo 世界");
}

#[test]
fn apostrophe_is_not_escaped_in_double_quoted_values() {
    let a = attr("title").value("it's fine");
    assert_eq!(a.render(), "title=\"it's fine\"");
}

#[test]
fn empty_text_renders_empty() {
    let n: Node = "".into();
    assert_eq!(n.render(), "");
}

#[test]
fn svg_elements_keep_closing_tags() {
    assert_eq!(el("circle").render(), "<circle></circle>");
    let out = el("rect")
        .append_attrs(vec![attr("width").value("100")])
        .render();
    assert_eq!(out, r#"<rect width="100"></rect>"#);
    assert_eq!(el("clipPath").render(), "<clipPath></clipPath>");
    assert_eq!(
        el("feGaussianBlur").render(),
        "<feGaussianBlur></feGaussianBlur>"
    );
}

#[test]
fn html_void_element_no_attrs() {
    assert_eq!(el("br").render(), "<br>");
}

#[test]
fn html_void_element_with_attrs() {
    let html = el("img")
        .append_attrs(vec![attr("src").value("x.png")])
        .render();
    assert_eq!(html, "<img src=\"x.png\">");
}

#[test]
fn render_raw_node_does_not_escape() {
    let n: Node = Node::Raw("<b>bold & unsafe</b>".into());
    assert_eq!(
        crate::renderable::Renderable::render(&n),
        "<b>bold & unsafe</b>"
    );
}

#[test]
fn attribute_order_is_preserved() {
    let e = el("div").append_attrs(vec![
        attr("id").value("main"),
        attr("class").value("card"),
        attr("hidden"),
    ]);
    assert_eq!(e.render(), r#"<div id="main" class="card" hidden></div>"#);
}
