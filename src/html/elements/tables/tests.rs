use super::*;

#[test]
fn table_element() {
    assert_eq!(table().render(), "<table></table>");
}

#[test]
fn caption_element() {
    assert_eq!(caption().render(), "<caption></caption>");
}

#[test]
fn colgroup_attrs() {
    assert_eq!(
        colgroup().span("3").render(),
        r#"<colgroup span="3"></colgroup>"#
    );
}

#[test]
fn col_attrs() {
    assert_eq!(col().span("2").render(), r#"<col span="2">"#);
}

#[test]
fn tbody_element() {
    assert_eq!(tbody().render(), "<tbody></tbody>");
}

#[test]
fn thead_element() {
    assert_eq!(thead().render(), "<thead></thead>");
}

#[test]
fn tfoot_element() {
    assert_eq!(tfoot().render(), "<tfoot></tfoot>");
}

#[test]
fn tr_element() {
    assert_eq!(tr().render(), "<tr></tr>");
}

#[test]
fn td_attrs() {
    assert_eq!(td().colspan("2").render(), r#"<td colspan="2"></td>"#);
    assert_eq!(td().rowspan("3").render(), r#"<td rowspan="3"></td>"#);
    assert_eq!(
        td().headers("h1 h2").render(),
        r#"<td headers="h1 h2"></td>"#
    );
}

#[test]
fn th_attrs() {
    assert_eq!(th().colspan("2").render(), r#"<th colspan="2"></th>"#);
    assert_eq!(th().rowspan("3").render(), r#"<th rowspan="3"></th>"#);
    assert_eq!(
        th().headers("h1 h2").render(),
        r#"<th headers="h1 h2"></th>"#
    );
    assert_eq!(th().scope("row").render(), r#"<th scope="row"></th>"#);
    assert_eq!(th().abbr("Full").render(), r#"<th abbr="Full"></th>"#);
}
