use super::*;

#[test]
fn canvas_attrs() {
    assert_eq!(
        canvas().width("300").render(),
        r#"<canvas width="300"></canvas>"#
    );
    assert_eq!(
        canvas().height("200").render(),
        r#"<canvas height="200"></canvas>"#
    );
}

#[test]
fn details_attrs() {
    assert_eq!(details().render(), "<details></details>");
}

#[test]
fn details_boolean_attrs_table() {
    let cases = [(
        "open",
        details().open_attr().render(),
        r#"<details open></details>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn summary_element() {
    assert_eq!(summary().render(), "<summary></summary>");
}

#[test]
fn dialog_attrs() {
    assert_eq!(dialog().render(), r#"<dialog></dialog>"#);
}

#[test]
fn dialog_boolean_attrs_table() {
    let cases = [(
        "open",
        dialog().open_attr().render(),
        r#"<dialog open></dialog>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn script_attrs() {
    assert_eq!(
        script().src("app.js").render(),
        r#"<script src="app.js"></script>"#
    );
    assert_eq!(
        script().type_attr("module").render(),
        r#"<script type="module"></script>"#
    );
    assert_eq!(
        script().integrity("sha384-abc").render(),
        r#"<script integrity="sha384-abc"></script>"#
    );
    assert_eq!(
        script().crossorigin("anonymous").render(),
        r#"<script crossorigin="anonymous"></script>"#
    );
    assert_eq!(
        script().nonce("abc").render(),
        r#"<script nonce="abc"></script>"#
    );
    assert_eq!(
        script().referrerpolicy("no-referrer").render(),
        r#"<script referrerpolicy="no-referrer"></script>"#
    );
    assert_eq!(
        script().blocking("render").render(),
        r#"<script blocking="render"></script>"#
    );
}

#[test]
fn script_boolean_attrs_table() {
    let cases = [
        (
            "async",
            script().async_attr().render(),
            r#"<script async></script>"#,
        ),
        (
            "defer",
            script().defer_attr().render(),
            r#"<script defer></script>"#,
        ),
        (
            "nomodule",
            script().nomodule().render(),
            r#"<script nomodule></script>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn noscript_element() {
    assert_eq!(noscript().render(), "<noscript></noscript>");
}

#[test]
fn template_element() {
    assert_eq!(template().render(), "<template></template>");
}

#[test]
fn slot_attrs() {
    assert_eq!(
        slot().name("header").render(),
        r#"<slot name="header"></slot>"#
    );
}
