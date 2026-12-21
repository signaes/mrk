//! filter transfer elements.

use super::super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFeFuncA,
    "feFuncA",
    table_values(
        "tableValues",
        r#"Tabulated values for the alpha transfer function.

A list of numbers the input alpha is mapped through."#
    ),
    slope("slope", r#"Linear slope of the transfer function."#),
    intercept("intercept", r#"Linear intercept."#),
    amplitude(
        "amplitude",
        r#"Amplitude of the periodic transfer function."#
    ),
    exponent("exponent", r#"Exponent of the periodic transfer function."#),
    offset("offset", r#"Constant offset added to the result."#)
);

define_svg_element!(
    SvgFeFuncR,
    "feFuncR",
    table_values(
        "tableValues",
        r#"Tabulated values for the red transfer function."#
    ),
    slope("slope", r#"Linear slope."#),
    intercept("intercept", r#"Linear intercept."#),
    amplitude("amplitude", r#"Periodic amplitude."#),
    exponent("exponent", r#"Periodic exponent."#),
    offset("offset", r#"Constant offset."#)
);

define_svg_element!(
    SvgFeFuncG,
    "feFuncG",
    table_values(
        "tableValues",
        r#"Tabulated values for the green transfer function."#
    ),
    slope("slope", r#"Linear slope."#),
    intercept("intercept", r#"Linear intercept."#),
    amplitude("amplitude", r#"Periodic amplitude."#),
    exponent("exponent", r#"Periodic exponent."#),
    offset("offset", r#"Constant offset."#)
);

define_svg_element!(
    SvgFeFuncB,
    "feFuncB",
    table_values(
        "tableValues",
        r#"Tabulated values for the blue transfer function."#
    ),
    slope("slope", r#"Linear slope."#),
    intercept("intercept", r#"Linear intercept."#),
    amplitude("amplitude", r#"Periodic amplitude."#),
    exponent("exponent", r#"Periodic exponent."#),
    offset("offset", r#"Constant offset."#)
);

factory!(
    /// Create a new [`SvgFeFuncA`] element (`<feFuncA>`).
    fe_func_a,
    SvgFeFuncA
);

factory!(
    /// Create a new [`SvgFeFuncR`] element (`<feFuncR>`).
    fe_func_r,
    SvgFeFuncR
);

factory!(
    /// Create a new [`SvgFeFuncG`] element (`<feFuncG>`).
    fe_func_g,
    SvgFeFuncG
);

factory!(
    /// Create a new [`SvgFeFuncB`] element (`<feFuncB>`).
    fe_func_b,
    SvgFeFuncB
);
