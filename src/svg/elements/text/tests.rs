use super::*;

#[test]
fn text_attrs() {
    assert_eq!(
        text().x("10").y("20").rotate("5").render(),
        r#"<text x="10" y="20" rotate="5"></text>"#
    );
}

#[test]
fn tspan_attrs() {
    assert_eq!(
        tspan().dx("2").dy("3").render(),
        r#"<tspan dx="2" dy="3"></tspan>"#
    );
}

#[test]
fn text_path_attrs() {
    assert_eq!(
        text_path().start_offset("10%").side("right").render(),
        r#"<textPath startOffset="10%" side="right"></textPath>"#
    );
}
