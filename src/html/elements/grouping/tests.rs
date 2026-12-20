use super::*;

#[test]
fn p_element() {
    assert_eq!(p().render(), "<p></p>");
}

#[test]
fn hr_element() {
    assert_eq!(hr().render(), "<hr>");
}

#[test]
fn pre_attrs() {
    assert_eq!(pre().tabindex("0").render(), r#"<pre tabindex="0"></pre>"#);
    assert_eq!(pre().wrap("soft").render(), r#"<pre wrap="soft"></pre>"#);
    assert_eq!(pre().name("code").render(), r#"<pre name="code"></pre>"#);
    assert_eq!(pre().cols("80").render(), r#"<pre cols="80"></pre>"#);
}

#[test]
fn pre_boolean_attrs_table() {
    let cases = [(
        "autofocus",
        pre().autofocus().render(),
        r#"<pre autofocus></pre>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn blockquote_attrs() {
    assert_eq!(
        blockquote().cite("http://example.com").render(),
        r#"<blockquote cite="http://example.com"></blockquote>"#
    );
}

#[test]
fn ol_attrs() {
    assert_eq!(ol().type_attr("1").render(), r#"<ol type="1"></ol>"#);
    assert_eq!(ol().start("5").render(), r#"<ol start="5"></ol>"#);
}

#[test]
fn ol_boolean_attrs_table() {
    let cases = [(
        "reversed",
        ol().reversed().render(),
        r#"<ol reversed></ol>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn ul_element() {
    assert_eq!(ul().render(), "<ul></ul>");
}

#[test]
fn menu_element() {
    assert_eq!(menu().render(), "<menu></menu>");
}

#[test]
fn li_attrs() {
    assert_eq!(li().value("3").render(), r#"<li value="3"></li>"#);
}

#[test]
fn dl_element() {
    assert_eq!(dl().render(), "<dl></dl>");
}

#[test]
fn dt_element() {
    assert_eq!(dt().render(), "<dt></dt>");
}

#[test]
fn dd_element() {
    assert_eq!(dd().render(), "<dd></dd>");
}

#[test]
fn figure_element() {
    assert_eq!(figure().render(), "<figure></figure>");
}

#[test]
fn figcaption_element() {
    assert_eq!(figcaption().render(), "<figcaption></figcaption>");
}

#[test]
fn div_element() {
    assert_eq!(div().render(), "<div></div>");
}
