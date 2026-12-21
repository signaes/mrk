//! Masking elements: `<mask>`, `<clipPath>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgMask,
    "mask",
    x("x", r#"X coordinate of the mask region (default `-10%`)."#),
    y("y", r#"Y coordinate of the mask region (default `-10%`)."#),
    width("width", r#"Width of the mask region (default `120%`)."#),
    height("height", r#"Height of the mask region (default `120%`)."#),
    mask_units(
        "maskUnits",
        r#"Units for `x`/`y`/`width`/`height` of the mask region.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    ),
    mask_content_units(
        "maskContentUnits",
        r#"Units for the contents of the mask.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    )
);

define_svg_element!(
    SvgClipPath,
    "clipPath",
    clip_path_units(
        "clipPathUnits",
        r#"Coordinate system for the clip path's contents.

One of `userSpaceOnUse` (default) or `objectBoundingBox`."#
    )
);

factory!(
    /// Create a new [`SvgMask`] element (`<mask>`).
    mask,
    SvgMask
);
factory!(
    /// Create a new [`SvgClipPath`] element (`<clipPath>`).
    clip_path,
    SvgClipPath
);

#[cfg(test)]
mod tests;
