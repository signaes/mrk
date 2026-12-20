use super::*;

#[test]
fn a_attrs() {
    assert_eq!(a().href("/page").render(), r#"<a href="/page"></a>"#);
    assert_eq!(a().target("_blank").render(), r#"<a target="_blank"></a>"#);
    assert_eq!(a().rel("noopener").render(), r#"<a rel="noopener"></a>"#);
    assert_eq!(a().hreflang("en").render(), r#"<a hreflang="en"></a>"#);
    assert_eq!(
        a().type_attr("text/html").render(),
        r#"<a type="text/html"></a>"#
    );
    assert_eq!(a().ping("/track").render(), r#"<a ping="/track"></a>"#);
    assert_eq!(
        a().referrerpolicy("no-referrer").render(),
        r#"<a referrerpolicy="no-referrer"></a>"#
    );
}

#[test]
fn a_boolean_attrs_table() {
    let cases = [("download", a().download().render(), r#"<a download></a>"#)];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn em_element() {
    assert_eq!(em().render(), "<em></em>");
}

#[test]
fn strong_element() {
    assert_eq!(strong().render(), "<strong></strong>");
}

#[test]
fn small_element() {
    assert_eq!(small().render(), "<small></small>");
}

#[test]
fn s_element() {
    assert_eq!(s().render(), "<s></s>");
}

#[test]
fn cite_element() {
    assert_eq!(cite().render(), "<cite></cite>");
}

#[test]
fn q_attrs() {
    assert_eq!(
        q().cite("http://example.com").render(),
        r#"<q cite="http://example.com"></q>"#
    );
}

#[test]
fn dfn_element() {
    assert_eq!(dfn().render(), "<dfn></dfn>");
}

#[test]
fn abbr_attrs() {
    assert_eq!(
        abbr().title_attr("HyperText Markup Language").render(),
        r#"<abbr title="HyperText Markup Language"></abbr>"#
    );
}

#[test]
fn ruby_element() {
    assert_eq!(ruby().render(), "<ruby></ruby>");
}

#[test]
fn rt_element() {
    assert_eq!(rt().render(), "<rt></rt>");
}

#[test]
fn rp_element() {
    assert_eq!(rp().render(), "<rp></rp>");
}

#[test]
fn data_attrs() {
    assert_eq!(data().value("123").render(), r#"<data value="123"></data>"#);
}

#[test]
fn time_attrs() {
    assert_eq!(
        time().datetime("2024-01-01").render(),
        r#"<time datetime="2024-01-01"></time>"#
    );
}

#[test]
fn code_element() {
    assert_eq!(code().render(), "<code></code>");
}

#[test]
fn var_element() {
    assert_eq!(var().render(), "<var></var>");
}

#[test]
fn samp_element() {
    assert_eq!(samp().render(), "<samp></samp>");
}

#[test]
fn kbd_element() {
    assert_eq!(kbd().render(), "<kbd></kbd>");
}

#[test]
fn sub_element() {
    assert_eq!(sub().render(), "<sub></sub>");
}

#[test]
fn sup_element() {
    assert_eq!(sup().render(), "<sup></sup>");
}

#[test]
fn i_element() {
    assert_eq!(i().render(), "<i></i>");
}

#[test]
fn b_element() {
    assert_eq!(b().render(), "<b></b>");
}

#[test]
fn u_element() {
    assert_eq!(u().render(), "<u></u>");
}

#[test]
fn mark_element() {
    assert_eq!(mark().render(), "<mark></mark>");
}

#[test]
fn bdi_element() {
    assert_eq!(bdi().render(), "<bdi></bdi>");
}

#[test]
fn bdo_element() {
    assert_eq!(bdo().render(), "<bdo></bdo>");
}

#[test]
fn span_element() {
    assert_eq!(span().render(), "<span></span>");
}

#[test]
fn br_element() {
    assert_eq!(br().render(), "<br>");
}

#[test]
fn wbr_element() {
    assert_eq!(wbr().render(), "<wbr>");
}
