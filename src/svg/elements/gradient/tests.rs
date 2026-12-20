use super::*;

#[test]
fn linear_gradient_attrs() {
    assert_eq!(
        linear_gradient().x1("0%").x2("100%").render(),
        r#"<linearGradient x1="0%" x2="100%"></linearGradient>"#
    );
}

#[test]
fn radial_gradient_attrs() {
    assert_eq!(
        radial_gradient()
            .cx("50%")
            .fx("25%")
            .fy("75%")
            .fr("10%")
            .render(),
        r#"<radialGradient cx="50%" fx="25%" fy="75%" fr="10%"></radialGradient>"#
    );
}

#[test]
fn stop_attrs() {
    assert_eq!(
        stop().offset("0%").stop_color("red").render(),
        r#"<stop offset="0%" stop-color="red"></stop>"#
    );
}
