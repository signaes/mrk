use super::*;
use crate::names::{AttributeName, AttributeValue};
use crate::renderable::Renderable;

#[test]
fn builder_creates_keyvalue() {
    let a = attr("href").value("/");
    assert_eq!(a.key, "href");
    assert_eq!(a.attr, AttributeType::KeyValue(AttributeValue::from("/")));
    assert_eq!(a.render(), "href=\"/\"");
}

#[test]
fn builder_creates_bool() {
    let a = attr("disabled");
    assert_eq!(a.key, "disabled");
    assert_eq!(a.attr, AttributeType::Bool);
    assert_eq!(a.render(), "disabled");
}

#[test]
fn builder_accepts_owned_key() {
    let a = attr(String::from("data-dynamic")).value("x");
    assert_eq!(a.key, "data-dynamic");
    assert_eq!(a.render(), "data-dynamic=\"x\"");
}

#[test]
fn value_accepts_string_and_cow() {
    let from_string = attr("class").value(String::from("card"));
    assert_eq!(from_string.render(), "class=\"card\"");

    let from_cow = attr("title").value(std::borrow::Cow::Borrowed("tip"));
    assert_eq!(from_cow.render(), "title=\"tip\"");
}

#[test]
fn value_replaces_previous_flavor() {
    let a = attr("disabled").value("false");
    assert_eq!(a.render(), "disabled=\"false\"");
}

#[test]
fn struct_literal_construction() {
    let a = Attribute {
        key: AttributeName::from("id"),
        attr: AttributeType::KeyValue(AttributeValue::from("main")),
    };
    assert_eq!(a.key, "id");
    assert_eq!(a.render(), "id=\"main\"");
}

#[test]
fn direct_mutation_keeps_key_and_value_together() {
    let mut a = Attribute::new("class");
    a.attr = AttributeType::KeyValue(AttributeValue::from("container"));
    assert_eq!(a.key, "class");
    assert_eq!(a.render(), "class=\"container\"");
}
