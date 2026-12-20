use super::*;

#[test]
fn filter_no_attrs() {
    assert_eq!(filter().render(), "<filter></filter>");
}

#[test]
fn fe_blend_attrs() {
    assert_eq!(
        fe_blend().mode("multiply").render(),
        r#"<feBlend mode="multiply"></feBlend>"#
    );
}

#[test]
fn fe_gaussian_blur_attrs() {
    assert_eq!(
        fe_gaussian_blur().std_deviation("2").render(),
        r#"<feGaussianBlur stdDeviation="2"></feGaussianBlur>"#
    );
}

#[test]
fn fe_offset_attrs() {
    assert_eq!(
        fe_offset().dx("10").render(),
        r#"<feOffset dx="10"></feOffset>"#
    );
}

#[test]
fn fe_turbulence_attrs() {
    assert_eq!(
        fe_turbulence().base_frequency("0.05").render(),
        r#"<feTurbulence baseFrequency="0.05"></feTurbulence>"#
    );
}

#[test]
fn fe_composite_operator() {
    assert_eq!(
        fe_composite().operator("over").render(),
        r#"<feComposite operator="over"></feComposite>"#
    );
}

#[test]
fn fe_color_matrix_type_attr() {
    assert_eq!(
        fe_color_matrix()
            .type_attr("matrix")
            .values("1 0 0 0")
            .render(),
        r#"<feColorMatrix type="matrix" values="1 0 0 0"></feColorMatrix>"#
    );
}

#[test]
fn fe_turbulence_seed() {
    assert_eq!(
        fe_turbulence().seed("1").type_attr("fractalNoise").render(),
        r#"<feTurbulence seed="1" type="fractalNoise"></feTurbulence>"#
    );
}
