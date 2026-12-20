use super::*;

#[test]
fn svg_root_attrs() {
    assert_eq!(
        svg()
            .xmlns("http://www.w3.org/2000/svg")
            .view_box("0 0 100 100")
            .render(),
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"></svg>"#
    );
}

#[test]
fn g_and_defs_have_no_attrs() {
    assert_eq!(g().render(), "<g></g>");
    assert_eq!(defs().render(), "<defs></defs>");
}

#[test]
fn use_attrs() {
    assert_eq!(
        use_().href("#icon").x("10").y("10").render(),
        r##"<use href="#icon" x="10" y="10"></use>"##
    );
}

#[test]
fn switch_attrs() {
    assert_eq!(
        switch().system_language("en").render(),
        r#"<switch systemLanguage="en"></switch>"#
    );
}

#[test]
fn marker_attrs() {
    assert_eq!(
        marker()
            .marker_width("8")
            .marker_height("8")
            .ref_x("4")
            .ref_y("4")
            .marker_units("strokeWidth")
            .orient("auto")
            .render(),
        r#"<marker markerWidth="8" markerHeight="8" refX="4" refY="4" markerUnits="strokeWidth" orient="auto"></marker>"#
    );
}

#[test]
fn symbol_attrs() {
    assert_eq!(
        symbol().view_box("0 0 24 24").render(),
        r#"<symbol viewBox="0 0 24 24"></symbol>"#
    );
}
