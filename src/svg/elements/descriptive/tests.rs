use super::*;

#[test]
fn descriptive_no_attrs() {
    assert_eq!(title().render(), "<title></title>");
    assert_eq!(desc().render(), "<desc></desc>");
    assert_eq!(metadata().render(), "<metadata></metadata>");
}

#[test]
fn foreign_object_attrs() {
    assert_eq!(
        foreign_object()
            .x("0")
            .y("0")
            .width("100")
            .height("50")
            .render(),
        r#"<foreignObject x="0" y="0" width="100" height="50"></foreignObject>"#
    );
}

#[test]
fn descriptive_globals_render_in_order() {
    assert_eq!(
        title().id("t").class("heading").lang_global("en").render(),
        r#"<title id="t" class="heading" lang="en"></title>"#
    );
    assert_eq!(
        desc().id("d").onclick("f()").render(),
        r#"<desc id="d" onclick="f()"></desc>"#
    );
}
