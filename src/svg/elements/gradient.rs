//! Gradient elements: `<linearGradient>`, `<radialGradient>`, `<stop>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgLinearGradient,
    "linearGradient",
    x1(
        "x1",
        r#"X coordinate of the first point defining the gradient direction.

By default the gradient is horizontal, from `x1=0%` to `x2=100%`."#
    ),
    y1("y1", r#"Y coordinate of the first point (default `0%`)."#),
    x2(
        "x2",
        r#"X coordinate of the second point (default `100%`)."#
    ),
    y2("y2", r#"Y coordinate of the second point (default `0%`)."#),
    gradient_units(
        "gradientUnits",
        r#"Units used for the gradient vector.

One of `objectBoundingBox` (default) or `userSpaceOnUse`."#
    ),
    spread_method(
        "spreadMethod",
        r#"Method to use outside the gradient.

One of `pad` (default), `reflect`, `repeat`."#
    ),
    gradient_transform(
        "gradientTransform",
        r#"Transform applied to the gradient.

A list of transform functions (e.g. `rotate(45)`)."#
    ),
    href(
        "href",
        r#"Reference to another gradient from which to inherit stops."#
    )
);

define_svg_element!(
    SvgRadialGradient,
    "radialGradient",
    cx(
        "cx",
        r#"X coordinate of the gradient center (default `50%`)."#
    ),
    cy(
        "cy",
        r#"Y coordinate of the gradient center (default `50%`)."#
    ),
    r("r", r#"Radius of the gradient (default `50%`)."#),
    fx("fx", r#"X coordinate of the focal point (default `cx`)."#),
    fy("fy", r#"Y coordinate of the focal point (default `cy`)."#),
    fr("fr", r#"Focal point radius (default `0`)."#),
    gradient_units("gradientUnits", r#"Units for the gradient geometry."#),
    spread_method(
        "spreadMethod",
        r#"Method to use outside the gradient.

One of `pad`, `reflect`, `repeat`."#
    ),
    gradient_transform("gradientTransform", r#"Transform applied to the gradient."#),
    href(
        "href",
        r#"Reference to another gradient from which to inherit stops."#
    )
);

define_svg_element!(
    SvgStop,
    "stop",
    offset(
        "offset",
        r#"Stop's position along the gradient (a `<number>` or `<percentage>`).

`0` represents the gradient's start; `1` (or `100%`) the end. Values in
between map interpolations."#
    ),
    stop_color("stop-color", r#"Color of the stop (default `black`)."#),
    stop_opacity("stop-opacity", r#"Opacity of the stop (default `1`)."#)
);

factory!(
    /// Create a new [`SvgLinearGradient`] element (`<linearGradient>`).
    linear_gradient,
    SvgLinearGradient
);
factory!(
    /// Create a new [`SvgRadialGradient`] element (`<radialGradient>`).
    radial_gradient,
    SvgRadialGradient
);
factory!(
    /// Create a new [`SvgStop`] element (`<stop>`).
    stop,
    SvgStop
);

#[cfg(test)]
mod tests;
