use super::*;

#[test]
fn ins_element() {
    assert_eq!(ins().render(), "<ins></ins>");
}

#[test]
fn del_element() {
    assert_eq!(del().render(), "<del></del>");
}

#[test]
fn ins_attrs() {
    assert_eq!(
        ins().cite("http://example.com").render(),
        r#"<ins cite="http://example.com"></ins>"#
    );
    assert_eq!(
        ins().datetime("2024-01-01").render(),
        r#"<ins datetime="2024-01-01"></ins>"#
    );
}

#[test]
fn del_attrs() {
    assert_eq!(
        del().cite("http://example.com").render(),
        r#"<del cite="http://example.com"></del>"#
    );
    assert_eq!(
        del().datetime("2024-01-01").render(),
        r#"<del datetime="2024-01-01"></del>"#
    );
}
