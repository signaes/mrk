//! filter container elements.

use super::super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFilter,
    "filter",
    x(
        "x",
        r#"X coordinate of the filter region (default `-10%`)."#
    ),
    y(
        "y",
        r#"Y coordinate of the filter region (default `-10%`)."#
    ),
    width("width", r#"Width of the filter region (default `120%`)."#),
    height("height", r#"Height of the filter region (default `120%`)."#),
    filter_units(
        "filterUnits",
        r#"Units used for `x`/`y`/`width`/`height` of the filter region.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    ),
    primitive_units(
        "primitiveUnits",
        r#"Units for any child primitive's coordinates.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    )
);

factory!(
    /// Create a new [`SvgFilter`] element (`<filter>`).
    filter,
    SvgFilter
);
