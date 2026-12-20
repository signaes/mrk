use super::*;

fn attr_list(pairs: &[(&'static str, &'static str)]) -> Vec<crate::attributes::Attribute> {
    use crate::attributes::attr;
    pairs.iter().map(|(k, v)| attr(*k).value(*v)).collect()
}

#[test]
fn circle_attrs() {
    let el = attr_list(&[("cx", "50"), ("cy", "50"), ("r", "40")]);
    assert_eq!(
        circle().append_attrs(el.clone()).render(),
        r#"<circle cx="50" cy="50" r="40"></circle>"#
    );
}

#[test]
fn ellipse_attrs() {
    let el = attr_list(&[("cx", "50"), ("cy", "50"), ("rx", "40"), ("ry", "20")]);
    assert_eq!(
        ellipse().append_attrs(el.clone()).render(),
        r#"<ellipse cx="50" cy="50" rx="40" ry="20"></ellipse>"#
    );
}

#[test]
fn line_attrs() {
    let el = attr_list(&[("x1", "0"), ("y1", "0"), ("x2", "100"), ("y2", "100")]);
    assert_eq!(
        line().append_attrs(el.clone()).render(),
        r#"<line x1="0" y1="0" x2="100" y2="100"></line>"#
    );
}

#[test]
fn polyline_attrs() {
    let el = attr_list(&[("points", "0,0 50,50 100,0")]);
    assert_eq!(
        polyline().append_attrs(el.clone()).render(),
        r#"<polyline points="0,0 50,50 100,0"></polyline>"#
    );
}

#[test]
fn polygon_attrs() {
    let el = attr_list(&[("points", "0,0 100,0 50,100")]);
    assert_eq!(
        polygon().append_attrs(el.clone()).render(),
        r#"<polygon points="0,0 100,0 50,100"></polygon>"#
    );
}

#[test]
fn rect_attrs() {
    let el = attr_list(&[
        ("x", "10"),
        ("y", "10"),
        ("width", "100"),
        ("height", "50"),
        ("rx", "5"),
    ]);
    assert_eq!(
        rect().append_attrs(el.clone()).render(),
        r#"<rect x="10" y="10" width="100" height="50" rx="5"></rect>"#
    );
}

#[test]
fn path_attrs() {
    let el = attr_list(&[("d", "M 0 0 L 100 100")]);
    assert_eq!(
        path().append_attrs(el.clone()).render(),
        r#"<path d="M 0 0 L 100 100"></path>"#
    );
}

#[test]
fn shapes_render_with_closing_tag_when_no_attrs() {
    assert_eq!(rect().render(), "<rect></rect>");
    assert_eq!(path().render(), "<path></path>");
}

#[test]
fn shapes_render_single_attr() {
    assert_eq!(circle().cx("50").render(), r#"<circle cx="50"></circle>"#);
    assert_eq!(rect().width("100").render(), r#"<rect width="100"></rect>"#);
}
