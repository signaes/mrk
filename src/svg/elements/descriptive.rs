//! Descriptive elements: `<title>`, `<desc>`, `<metadata>`, `<foreignObject>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(SvgTitle, "title");

define_svg_element!(SvgDesc, "desc");

define_svg_element!(SvgMetadata, "metadata");

define_svg_element!(
    SvgForeignObject,
    "foreignObject",
    x("x", r#"X coordinate of the foreign object's location."#),
    y("y", r#"Y coordinate of the foreign object's location."#),
    width(
        "width",
        r#"Width of the foreign object (must be a `<length>`). Required."#
    ),
    height(
        "height",
        r#"Height of the foreign object (must be a `<length>`). Required."#
    )
);

factory!(
    /// Create a new [`SvgTitle`] element (`<title>`).
    title,
    SvgTitle
);
factory!(
    /// Create a new [`SvgDesc`] element (`<desc>`).
    desc,
    SvgDesc
);
factory!(
    /// Create a new [`SvgMetadata`] element (`<metadata>`).
    metadata,
    SvgMetadata
);
factory!(
    /// Create a new [`SvgForeignObject`] element (`<foreignObject>`).
    foreign_object,
    SvgForeignObject
);

#[cfg(test)]
mod tests;
