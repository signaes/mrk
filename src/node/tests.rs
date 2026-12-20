use super::*;
use crate::element::el;
use crate::renderable::Renderable;
use std::borrow::Cow;

#[test]
fn from_str_creates_borrowed_text() {
    let n: Node = "hello".into();
    assert_eq!(n, Node::Text(Cow::Borrowed("hello")));
    assert_eq!(n.render(), "hello");
}

#[test]
fn from_string_creates_owned_text() {
    let owned = String::from("dynamic");
    let n: Node = owned.into();
    assert_eq!(n, Node::Text(Cow::Owned(String::from("dynamic"))));
    assert_eq!(n.render(), "dynamic");
}

#[test]
fn from_cow_borrowed_text() {
    let borrowed: Cow<'static, str> = Cow::Borrowed("static");
    let n: Node = borrowed.into();
    assert_eq!(n, Node::Text(Cow::Borrowed("static")));
    assert_eq!(n.render(), "static");
}

#[test]
fn from_cow_owned_text() {
    let owned: Cow<'static, str> = Cow::Owned(String::from("owned-cow"));
    let n: Node = owned.into();
    assert_eq!(n, Node::Text(Cow::Owned(String::from("owned-cow"))));
    assert_eq!(n.render(), "owned-cow");
}

#[test]
fn from_element() {
    let e = el("div");
    let n: Node = e.into();
    assert_eq!(n, Node::Element(el("div")));
    assert_eq!(n.render(), "<div></div>");
}

#[test]
fn raw_node_renders_verbatim() {
    let n = Node::Raw(Cow::Borrowed("<br/>"));
    assert_eq!(n.render(), "<br/>");
}
