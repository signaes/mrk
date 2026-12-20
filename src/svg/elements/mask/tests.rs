use super::*;

#[test]
fn mask_no_attrs() {
    assert_eq!(mask().render(), "<mask></mask>");
}

#[test]
fn clip_path_attrs() {
    assert_eq!(
        clip_path().clip_path_units("userSpaceOnUse").render(),
        r#"<clipPath clipPathUnits="userSpaceOnUse"></clipPath>"#
    );
}
