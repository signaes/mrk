//! Container elements: `<svg>`, `<g>`, `<defs>`, `<symbol>`, `<use>`,
//! `<a>`, `<switch>`, `<marker>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgSvg,
    "svg",
    x(
        "x",
        r#"X coordinate of the upper-left corner of the rendered region.

Used when this SVG is itself nested inside another SVG."#
    ),
    y(
        "y",
        r#"Y coordinate of the upper-left corner of the rendered region."#
    ),
    width(
        "width",
        r#"Width of the rendered region (a `<length>` or `auto`)."#
    ),
    height(
        "height",
        r#"Height of the rendered region (a `<length>` or `auto`)."#
    ),
    view_box(
        "viewBox",
        r#"Position and size of the SVG viewport in user space.

Four space-separated numbers: `min-x min-y width height` (e.g. `0 0 100 100`).
The SVG's internal coordinate system is mapped onto this box."#
    ),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"How to scale the SVG content when the aspect
ratio of `viewBox` differs from the aspect ratio of the rendered region.

A pair of alignment + meet/slice tokens (e.g. `xMidYMid meet`)."#
    ),
    xmlns(
        "xmlns",
        r#"XML namespace declaration. For standalone SVG: `http://www.w3.org/2000/svg`."#
    ),
    version(
        "version",
        r#"SVG language version (legacy; the only meaningful value is `1.1`)."#
    )
);

define_svg_element!(SvgG, "g");

define_svg_element!(SvgDefs, "defs");

define_svg_element!(
    SvgSymbol,
    "symbol",
    x("x", r#"X coordinate of the symbol's reference box."#),
    y("y", r#"Y coordinate of the symbol's reference box."#),
    width("width", r#"Width of the symbol's reference box."#),
    height("height", r#"Height of the symbol's reference box."#),
    ref_x(
        "refX",
        r#"Reference X within the symbol — used by `<use>` to anchor the
`x` attribute of the `<use>` element to a point inside the symbol."#
    ),
    ref_y(
        "refY",
        r#"Reference Y within the symbol — counterpart to `ref_x`."#
    ),
    ref_width(
        "refWidth",
        r#"Override the symbol's intrinsic width when used."#
    ),
    ref_height(
        "refHeight",
        r#"Override the symbol's intrinsic height when used."#
    ),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"Aspect-ratio handling for the symbol."#
    ),
    view_box("viewBox", r#"Internal coordinate system of the symbol."#)
);

define_svg_element!(
    SvgUse,
    "use",
    href(
        "href",
        r#"URL fragment or external reference to the symbol/element being reused.

Local references use a `#fragment` selector."#
    ),
    xlink_href(
        "xlink:href",
        r#"Legacy XLink href for the same purpose as `href`."#
    ),
    x("x", r#"X offset applied to the cloned element."#),
    y("y", r#"Y offset applied to the cloned element."#),
    width("width", r#"Override width of the cloned element."#),
    height("height", r#"Override height of the cloned element."#)
);

define_svg_element!(
    SvgA,
    "a",
    href(
        "href",
        r#"URL the link points to.

Within an SVG document, this can be a fragment identifier (`#id`) to create
internal navigation."#
    ),
    xlink_href(
        "xlink:href",
        r#"Legacy XLink href for the same purpose as `href`."#
    ),
    target(
        "target",
        r#"Name of the browsing context for the linked resource (HTML-style)."#
    ),
    download("download", r#"Present if the link is a download prompt."#)
);

define_svg_element!(
    SvgSwitch,
    "switch",
    required_features(
        "requiredFeatures",
        r#"Whitespace-separated list of feature strings that
must be supported by the user agent for the matching child to render."#
    ),
    required_extensions(
        "requiredExtensions",
        r#"Whitespace-separated list of extension names that
must be supported by the user agent."#
    ),
    system_language(
        "systemLanguage",
        r#"BCP 47 language tag; matching child is rendered only
when the user agent's language matches."#
    )
);

define_svg_element!(
    SvgMarker,
    "marker",
    ref_x(
        "refX",
        r#"Reference X within the marker — the marker's coordinate space
is anchored at `(ref_x, ref_y)` when placed."#
    ),
    ref_y("refY", r#"Reference Y within the marker."#),
    marker_units(
        "markerUnits",
        r#"Units used to size the marker.

One of `strokeWidth` (scales with the host path's stroke width) or
`userSpaceOnUse` (uses absolute user units)."#
    ),
    marker_width(
        "markerWidth",
        r#"Width of the marker's viewport (default `3`)."#
    ),
    marker_height(
        "markerHeight",
        r#"Height of the marker's viewport (default `3`)."#
    ),
    orient(
        "orient",
        r#"Orientation of the marker.

Either `auto` (rotate to follow path direction) or `auto-start-reverse`
(same, but flipped on reversed segments), or an angle like `90`."#
    ),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"Aspect-ratio handling for the marker."#
    ),
    view_box("viewBox", r#"Internal viewBox of the marker."#)
);

factory!(
    /// Create a new [`SvgSvg`] element (`<svg>`).
    svg,
    SvgSvg
);
factory!(
    /// Create a new [`SvgG`] element (`<g>`).
    g,
    SvgG
);
factory!(
    /// Create a new [`SvgDefs`] element (`<defs>`).
    defs,
    SvgDefs
);
factory!(
    /// Create a new [`SvgSymbol`] element (`<symbol>`).
    symbol,
    SvgSymbol
);
factory!(
    /// Create a new [`SvgUse`] element (`<use>`).
    ///
    /// Note: `use` is a Rust keyword; the factory is renamed to `use_`.
    use_,
    SvgUse
);
factory!(
    /// Create a new [`SvgA`] element (`<a>`).
    a,
    SvgA
);
factory!(
    /// Create a new [`SvgSwitch`] element (`<switch>`).
    switch,
    SvgSwitch
);
factory!(
    /// Create a new [`SvgMarker`] element (`<marker>`).
    marker,
    SvgMarker
);

#[cfg(test)]
mod tests;
