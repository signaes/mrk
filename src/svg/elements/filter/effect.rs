//! filter effect elements.

use super::super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFeDisplacementMap,
    "feDisplacementMap",
    in_("in", r#"Input graphic to displace."#),
    in2("in2", r#"Displacement map input (per-pixel offset data)."#),
    scale(
        "scale",
        r#"Displacement scale factor (a `<number>`).

Positive values displace in the same direction as the map; negative values
invert."#
    ),
    x_channel_selector(
        "xChannelSelector",
        r#"Color channel from the displacement map used for X.

One of `A`, `R`, `G`, `B` (default `A`)."#
    ),
    y_channel_selector(
        "yChannelSelector",
        r#"Color channel from the displacement map used for Y.

One of `A`, `R`, `G`, `B` (default `A`)."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeFlood,
    "feFlood",
    flood_color(
        "flood-color",
        r#"Fill color of the flood rectangle (default `black`)."#
    ),
    flood_opacity(
        "flood-opacity",
        r#"Opacity of the flood rectangle (default `1`)."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeGaussianBlur,
    "feGaussianBlur",
    in_("in", r#"Input graphic identifier."#),
    std_deviation(
        "stdDeviation",
        r#"Standard deviation of the blur (one or two values: `x[,y]`).

Each value is a `<number>` (interpreted as user units) or `0`."#
    ),
    edge_mode(
        "edgeMode",
        r#"Behavior at the edges.

One of `duplicate` (default), `wrap`, or `none`."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeImage,
    "feImage",
    href(
        "href",
        r#"URL of the image to load into the filter pipeline.

A data URL or HTTP(S) URL pointing to an image resource."#
    ),
    result("result", r#"Output identifier."#),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"Aspect-ratio handling for the image."#
    )
);

define_svg_element!(
    SvgFeMerge,
    "feMerge",
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeMergeNode,
    "feMergeNode",
    in_("in", r#"Input graphic identifier to merge."#)
);

define_svg_element!(
    SvgFeMorphology,
    "feMorphology",
    in_("in", r#"Input graphic identifier."#),
    operator(
        "operator",
        r#"Morphology operator: `erode` or `dilate` (default `erode`)."#
    ),
    radius(
        "radius",
        r#"Effect radius (default `0`). Two values for X/Y radius: `<rx>,<ry>`."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeOffset,
    "feOffset",
    in_("in", r#"Input graphic identifier."#),
    dx(
        "dx",
        r#"Horizontal offset (positive `<length>`; default `0`)."#
    ),
    dy(
        "dy",
        r#"Vertical offset (positive `<length>`; default `0`)."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeTile,
    "feTile",
    in_("in", r#"Input graphic identifier."#),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeTurbulence,
    "feTurbulence",
    base_frequency(
        "baseFrequency",
        r#"Base frequency of the turbulence noise.

Either a single value (same for both axes) or `<x>,<y>`."#
    ),
    num_octaves(
        "numOctaves",
        r#"Number of noise octaves (a positive integer, default `1`)."#
    ),
    seed(
        "seed",
        r#"Integer seed for the pseudo-random noise generator (default `0`)."#
    ),
    stitch_tiles(
        "stitchTiles",
        r#"How the turbulence tiles at the edges.

One of `stitch` (default) or `noStitch`."#
    ),
    type_attr(
        "type",
        r#"Fractal type: `fractalNoise` (default) or `fractalSum`."#
    ),
    result("result", r#"Output identifier."#)
);

factory!(
    /// Create a new [`SvgFeDisplacementMap`] element (`<feDisplacementMap>`).
    fe_displacement_map,
    SvgFeDisplacementMap
);

factory!(
    /// Create a new [`SvgFeFlood`] element (`<feFlood>`).
    fe_flood,
    SvgFeFlood
);

factory!(
    /// Create a new [`SvgFeGaussianBlur`] element (`<feGaussianBlur>`).
    fe_gaussian_blur,
    SvgFeGaussianBlur
);

factory!(
    /// Create a new [`SvgFeImage`] element (`<feImage>`).
    fe_image,
    SvgFeImage
);

factory!(
    /// Create a new [`SvgFeMerge`] element (`<feMerge>`).
    fe_merge,
    SvgFeMerge
);

factory!(
    /// Create a new [`SvgFeMergeNode`] element (`<feMergeNode>`).
    fe_merge_node,
    SvgFeMergeNode
);

factory!(
    /// Create a new [`SvgFeMorphology`] element (`<feMorphology>`).
    fe_morphology,
    SvgFeMorphology
);

factory!(
    /// Create a new [`SvgFeOffset`] element (`<feOffset>`).
    fe_offset,
    SvgFeOffset
);

factory!(
    /// Create a new [`SvgFeTile`] element (`<feTile>`).
    fe_tile,
    SvgFeTile
);

factory!(
    /// Create a new [`SvgFeTurbulence`] element (`<feTurbulence>`).
    fe_turbulence,
    SvgFeTurbulence
);
