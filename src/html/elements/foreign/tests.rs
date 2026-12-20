use super::*;

#[test]
fn math_element() {
    assert_eq!(math().render(), "<math></math>");
}

#[test]
fn svg_element() {
    assert_eq!(svg().render(), "<svg></svg>");
}

#[test]
fn svg_attrs() {
    assert_eq!(svg().width("100").render(), r#"<svg width="100"></svg>"#);
    assert_eq!(svg().height("200").render(), r#"<svg height="200"></svg>"#);
    assert_eq!(
        svg().view_box("0 0 100 100").render(),
        r#"<svg viewBox="0 0 100 100"></svg>"#
    );
    assert_eq!(
        svg().preserve_aspect_ratio("xMidYMid meet").render(),
        r#"<svg preserveAspectRatio="xMidYMid meet"></svg>"#
    );
    assert_eq!(
        svg().xmlns("http://www.w3.org/2000/svg").render(),
        r#"<svg xmlns="http://www.w3.org/2000/svg"></svg>"#
    );
    assert_eq!(
        svg().version("1.1").render(),
        r#"<svg version="1.1"></svg>"#
    );
}
