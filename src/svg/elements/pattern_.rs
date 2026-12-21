//! Pattern element: `<pattern>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgPattern,
    "pattern",
    x("x", r#"X coordinate of the pattern's reference rectangle."#),
    y("y", r#"Y coordinate of the pattern's reference rectangle."#),
    width("width", r#"Width of the pattern tile (default `0`)."#),
    height("height", r#"Height of the pattern tile (default `0`)."#),
    pattern_units(
        "patternUnits",
        r#"Units for `x`/`y`/`width`/`height` of the pattern itself.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    ),
    pattern_content_units(
        "patternContentUnits",
        r#"Units for the pattern's contents.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    ),
    pattern_transform("patternTransform", r#"Transform applied to the pattern."#),
    href(
        "href",
        r#"Reference to another pattern from which to inherit attributes."#
    ),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"Aspect-ratio handling for the pattern."#
    ),
    view_box("viewBox", r#"Internal viewBox of the pattern."#)
);

factory!(
    /// Create a new [`SvgPattern`] element (`<pattern>`).
    pattern,
    SvgPattern
);

#[cfg(test)]
mod tests;
