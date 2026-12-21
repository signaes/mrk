//! filter blend elements.

use super::super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFeBlend,
    "feBlend",
    in_(
        "in",
        r#"Identifier of the source graphic (the first operand of the blend).

For composition with `in2`, the `<filter>` chain must define an input with
this identifier."#
    ),
    in2("in2", r#"Identifier of the second operand of the blend."#),
    mode(
        "mode",
        r#"Blend mode to apply between the two input graphics.

One of `normal`, `multiply`, `screen`, `darken`, `lighten`, `overlay`,
`color-dodge`, `color-burn`, `hard-light`, `soft-light`, `difference`,
`exclusion`, `hue`, `saturation`, `color`, `luminosity`."#
    ),
    result(
        "result",
        r#"Identifier under which the filter primitive's output is exposed."#
    )
);

define_svg_element!(
    SvgFeColorMatrix,
    "feColorMatrix",
    in_("in", r#"Input graphic identifier."#),
    type_attr(
        "type",
        r#"Color matrix interpretation mode (note: the method name is
`type_attr` in this wrapper to avoid the Rust keyword).

One of `matrix`, `saturate`, `hueRotate`, `luminanceToAlpha`."#
    ),
    values(
        "values",
        r#"Comma/space-separated matrix values (a `matrix(…)` 4×5 or
single numeric value depending on `type`)."#
    ),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeComponentTransfer,
    "feComponentTransfer",
    in_("in", r#"Input graphic identifier."#),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeComposite,
    "feComposite",
    in_("in", r#"First operand of the composite operator."#),
    in2("in2", r#"Second operand."#),
    operator(
        "operator",
        r#"Composite operator (one of `over`, `in`, `out`, `atop`,
`xor`, `arithmetic`)."#
    ),
    k1("k1", r#"Arithmetic `k1` coefficient (default `0`)."#),
    k2("k2", r#"Arithmetic `k2` coefficient (default `0`)."#),
    k3("k3", r#"Arithmetic `k3` coefficient (default `0`)."#),
    k4("k4", r#"Arithmetic `k4` coefficient (default `0`)."#),
    result("result", r#"Output identifier."#)
);

define_svg_element!(
    SvgFeConvolveMatrix,
    "feConvolveMatrix",
    in_("in", r#"Input graphic identifier."#),
    kernel_matrix(
        "kernelMatrix",
        r#"Comma- or space-separated values for the convolution kernel."#
    ),
    divisor(
        "divisor",
        r#"Constant divisor for the convolution (default `1`).

Use a non-zero value to keep the output in a reasonable range."#
    ),
    bias(
        "bias",
        r#"Constant bias added to each channel after convolution (default `0`)."#
    ),
    target_x(
        "targetX",
        r#"X offset of the kernel matrix (positive integer)."#
    ),
    target_y(
        "targetY",
        r#"Y offset of the kernel matrix (positive integer)."#
    ),
    edge_mode(
        "edgeMode",
        r#"Behavior at the edges of the input.

One of `duplicate`, `wrap`, `none` (default)."#
    ),
    kernel_unit_length(
        "kernelUnitLength",
        r#"Length units for `dx`/`dy` of the kernel (in user units)."#
    ),
    preserve_alpha(
        "preserveAlpha",
        r#"Whether to keep alpha unchanged.

`true` keeps alpha intact; `false` (default) processes alpha as well."#
    ),
    order(
        "order",
        r#"Number of kernel rows/columns as `<cols>,<rows>`."#
    ),
    result("result", r#"Output identifier."#)
);

factory!(
    /// Create a new [`SvgFeBlend`] element (`<feBlend>`).
    fe_blend,
    SvgFeBlend
);

factory!(
    /// Create a new [`SvgFeColorMatrix`] element (`<feColorMatrix>`).
    fe_color_matrix,
    SvgFeColorMatrix
);

factory!(
    /// Create a new [`SvgFeComponentTransfer`] element (`<feComponentTransfer>`).
    fe_component_transfer,
    SvgFeComponentTransfer
);

factory!(
    /// Create a new [`SvgFeComposite`] element (`<feComposite>`).
    fe_composite,
    SvgFeComposite
);

factory!(
    /// Create a new [`SvgFeConvolveMatrix`] element (`<feConvolveMatrix>`).
    fe_convolve_matrix,
    SvgFeConvolveMatrix
);
