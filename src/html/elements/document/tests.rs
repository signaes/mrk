use super::*;
#[test]
fn html_element() {
    assert_eq!(html().render(), "<html></html>");
}

#[test]
fn head_element() {
    assert_eq!(head().render(), "<head></head>");
}

#[test]
fn title_element() {
    assert_eq!(title().render(), "<title></title>");
}

#[test]
fn base_attrs() {
    assert_eq!(base().href("/").render(), r#"<base href="/">"#);
    assert_eq!(
        base().target("_blank").render(),
        r#"<base target="_blank">"#
    );
}

#[test]
fn link_attrs() {
    assert_eq!(
        link().href("style.css").render(),
        r#"<link href="style.css">"#
    );
    assert_eq!(
        link().rel("stylesheet").render(),
        r#"<link rel="stylesheet">"#
    );
    assert_eq!(
        link().type_attr("text/css").render(),
        r#"<link type="text/css">"#
    );
    assert_eq!(link().media("screen").render(), r#"<link media="screen">"#);
    assert_eq!(link().sizes("32x32").render(), r#"<link sizes="32x32">"#);
    assert_eq!(
        link().crossorigin("anonymous").render(),
        r#"<link crossorigin="anonymous">"#
    );
    assert_eq!(
        link().integrity("sha384-abc").render(),
        r#"<link integrity="sha384-abc">"#
    );
    assert_eq!(link().hreflang("en").render(), r#"<link hreflang="en">"#);
    assert_eq!(
        link().referrerpolicy("no-referrer").render(),
        r#"<link referrerpolicy="no-referrer">"#
    );
    assert_eq!(link().as_attr("image").render(), r#"<link as="image">"#);
    assert_eq!(link().color("#fff").render(), r##"<link color="#fff">"##);
    assert_eq!(
        link().fetchpriority("high").render(),
        r#"<link fetchpriority="high">"#
    );
    assert_eq!(
        link().imagesizes("100vw").render(),
        r#"<link imagesizes="100vw">"#
    );
    assert_eq!(
        link().imagesrcset("img.webp").render(),
        r#"<link imagesrcset="img.webp">"#
    );
}

#[test]
fn link_boolean_attrs_table() {
    let cases = [("disabled", link().disabled().render(), r#"<link disabled>"#)];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn meta_attrs() {
    assert_eq!(
        meta().name("description").render(),
        r#"<meta name="description">"#
    );
    assert_eq!(
        meta().content("hello").render(),
        r#"<meta content="hello">"#
    );
    assert_eq!(
        meta().charset("UTF-8").render(),
        r#"<meta charset="UTF-8">"#
    );
    assert_eq!(
        meta().http_equiv("refresh").render(),
        r#"<meta http-equiv="refresh">"#
    );
    assert_eq!(meta().media("screen").render(), r#"<meta media="screen">"#);
}

#[test]
fn style_attrs() {
    assert_eq!(
        style().type_attr("text/css").render(),
        r#"<style type="text/css"></style>"#
    );
    assert_eq!(
        style().media("print").render(),
        r#"<style media="print"></style>"#
    );
    assert_eq!(
        style().nonce("abc").render(),
        r#"<style nonce="abc"></style>"#
    );
    assert_eq!(
        style().title("main").render(),
        r#"<style title="main"></style>"#
    );
    assert_eq!(
        style().blocking("render").render(),
        r#"<style blocking="render"></style>"#
    );
}
