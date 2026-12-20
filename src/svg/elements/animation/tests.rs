use super::*;

#[test]
fn animate_with_dur() {
    assert_eq!(
        animate().dur("3s").attribute_name("cx").render(),
        r#"<animate dur="3s" attributeName="cx"></animate>"#
    );
}

#[test]
fn set_with_to() {
    assert_eq!(
        set().to_attr("red").begin("0s").render(),
        r#"<set to="red" begin="0s"></set>"#
    );
}

#[test]
fn animate_transform_with_type() {
    assert_eq!(
        animate_transform().type_attr("scale").render(),
        r#"<animateTransform type="scale"></animateTransform>"#
    );
}

#[test]
fn animate_motion_with_path_and_rotation() {
    assert_eq!(
        animate_motion().path("M0 0").rotate("auto").render(),
        r#"<animateMotion path="M0 0" rotate="auto"></animateMotion>"#
    );
}
