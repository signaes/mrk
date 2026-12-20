use super::*;
use crate::attributes::attr;
use crate::names::TagName;
use crate::nodes;
use crate::renderable::Renderable;

#[test]
fn el_creates_empty_element() {
    let e = el("div");
    assert_eq!(e.name, "div");
    assert!(e.attributes.is_empty());
    assert!(e.children.is_empty());
}

#[test]
fn builder_chains() {
    let e = el("a")
        .append_attrs(vec![attr("href").value("/")])
        .set_children(nodes!["Home"]);

    assert_eq!(e.name, "a");
    assert_eq!(e.attributes.len(), 1);
    assert_eq!(e.children.len(), 1);
    assert_eq!(e.render(), r#"<a href="/">Home</a>"#);
}

#[test]
fn struct_literal_construction() {
    let e = Element {
        name: TagName::from("custom"),
        attributes: vec![],
        children: vec![],
    };
    assert_eq!(e.name, "custom");
}

#[test]
fn direct_field_mutation() {
    let mut e = el("div");
    e.attributes.push(attr("class").value("container"));
    e.children.push("Hello".into());
    assert_eq!(e.attributes.len(), 1);
    assert_eq!(e.children.len(), 1);
    assert_eq!(e.render(), r#"<div class="container">Hello</div>"#);
}

#[test]
fn push_attr_appends_single() {
    let e = el("div")
        .push_attr(attr("class").value("a"))
        .push_attr(attr("id").value("b"));
    assert_eq!(e.attributes.len(), 2);
    assert_eq!(e.attributes[0].key, "class");
    assert_eq!(e.attributes[1].key, "id");
    assert_eq!(e.render(), r#"<div class="a" id="b"></div>"#);
}

#[test]
fn attrs_appends_multiple() {
    let e = el("div")
        .append_attrs(vec![attr("class").value("a")])
        .append_attrs(vec![attr("id").value("b")]);
    assert_eq!(e.attributes.len(), 2);
    assert_eq!(e.render(), r#"<div class="a" id="b"></div>"#);
}

#[test]
fn set_attrs_replaces_existing() {
    let e = el("div")
        .append_attrs(vec![attr("class").value("a")])
        .set_attrs(vec![attr("id").value("b")]);
    assert_eq!(e.attributes.len(), 1);
    assert_eq!(e.attributes[0].key, "id");
    assert_eq!(e.render(), r#"<div id="b"></div>"#);
}

#[test]
fn el_accepts_owned_string() {
    let dynamic = String::from("dyn");
    let e = el(dynamic);
    assert_eq!(e.name, "dyn");
}

#[test]
fn set_children_replaces_existing() {
    let e = el("p")
        .set_children(nodes!["old"])
        .set_children(nodes!["new"]);
    assert_eq!(e.render(), "<p>new</p>");
}
