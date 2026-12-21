//! filter lighting elements.

use super::super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFeDiffuseLighting,
    "feDiffuseLighting",
    in_(
        "in",
        r#"Input graphic identifier (typically a normal map)."#
    ),
    surface_scale(
        "surfaceScale",
        r#"Surface scaling factor for the diffuse lighting (default `1`)."#
    ),
    diffuse_constant("diffuseConstant", r#"Diffuse constant `kd` (default `1`)."#),
    kernel_unit_length(
        "kernelUnitLength",
        r#"Length units for kernel sampling in user space."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeDistantLight,
    "feDistantLight",
    azimuth("azimuth", r#"Light direction's azimuth angle in degrees."#),
    elevation(
        "elevation",
        r#"Light direction's elevation angle in degrees."#
    )
);

define_svg_element!(
    SvgFePointLight,
    "fePointLight",
    x("x", r#"X coordinate of the light source in user space."#),
    y("y", r#"Y coordinate of the light source in user space."#),
    z("z", r#"Z coordinate of the light source in user space."#)
);

define_svg_element!(
    SvgFeSpecularLighting,
    "feSpecularLighting",
    in_("in", r#"Input graphic identifier."#),
    surface_scale("surfaceScale", r#"Surface scaling factor (default `1`)."#),
    specular_constant(
        "specularConstant",
        r#"Specular constant `ks` (default `1`)."#
    ),
    specular_exponent(
        "specularExponent",
        r#"Specular exponent `phong` (default `1`)."#
    ),
    kernel_unit_length("kernelUnitLength", r#"Length units for kernel sampling."#),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeSpotLight,
    "feSpotLight",
    x("x", r#"X coordinate of the light source."#),
    y("y", r#"Y coordinate of the light source."#),
    z("z", r#"Z coordinate of the light source."#),
    points_at_x("pointsAtX", r#"X coordinate that the spotlight points at."#),
    points_at_y("pointsAtY", r#"Y coordinate that the spotlight points at."#),
    points_at_z("pointsAtZ", r#"Z coordinate that the spotlight points at."#),
    specular_exponent("specularExponent", r#"Spotlight cone falloff exponent."#),
    limiting_cone_angle("limitingConeAngle", r#"Limiting cone angle in degrees."#)
);

factory!(
    /// Create a new [`SvgFeDiffuseLighting`] element (`<feDiffuseLighting>`).
    fe_diffuse_lighting,
    SvgFeDiffuseLighting
);

factory!(
    /// Create a new [`SvgFeDistantLight`] element (`<feDistantLight>`).
    fe_distant_light,
    SvgFeDistantLight
);

factory!(
    /// Create a new [`SvgFePointLight`] element (`<fePointLight>`).
    fe_point_light,
    SvgFePointLight
);

factory!(
    /// Create a new [`SvgFeSpecularLighting`] element (`<feSpecularLighting>`).
    fe_specular_lighting,
    SvgFeSpecularLighting
);

factory!(
    /// Create a new [`SvgFeSpotLight`] element (`<feSpotLight>`).
    fe_spot_light,
    SvgFeSpotLight
);
