use super::*;

#[test]
fn font_face_no_attrs() {
    assert_eq!(font_face().render(), "<font-face></font-face>");
}

#[test]
fn glyph_attrs() {
    assert_eq!(
        glyph().unicode("A").horiz_adv_x("500").lang("en").render(),
        r#"<glyph unicode="A" horiz-adv-x="500" lang="en"></glyph>"#
    );
}

#[test]
fn font_face_attrs() {
    assert_eq!(
        font_face()
            .font_family("Verdana")
            .units_per_em("1000")
            .render(),
        r#"<font-face font-family="Verdana" units-per-em="1000"></font-face>"#
    );
}
