use super::*;

#[test]
fn pattern_attrs() {
    assert_eq!(
        pattern()
            .width("20")
            .height("10")
            .pattern_units("userSpaceOnUse")
            .render(),
        r#"<pattern width="20" height="10" patternUnits="userSpaceOnUse"></pattern>"#
    );
}
