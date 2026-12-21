//! forms output elements.

use super::super::macros::{define_html_element, factory};

define_html_element!(
    HtmlOutput,
    "output",
    all,
    for_attr(
        "for",
        r#"Space-separated list of IDs of input elements whose values contribute to the calculation shown in the output.

A purely structural relationship; not used by the browser, but assistive technologies and the `output.htmlFor` IDL property expose it."#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the output is associated.

Allows `output` to participate in form submission even when not nested inside the form."#
    ),
    name(
        "name",
        r#"Name of the output element, submitted with the form as part of the name/value pair."#
    )
);

define_html_element!(
    HtmlProgress,
    "progress",
    all,
    value(
        "value",
        r#"Current value of the progress indicator (a valid floating-point number).

Must be between 0 and `max` (or 1 if `max` is omitted). Determines the position of the indicator."#
    ),
    max(
        "max",
        r#"Upper bound of the range (a valid floating-point number; default `1`).

The displayed value is the ratio `value / max`."#
    )
);

define_html_element!(
    HtmlMeter,
    "meter",
    all,
    value(
        "value",
        r#"Current value of the gauge (a valid floating-point number).

Required. Must be between `min` and `max`."#
    ),
    min(
        "min",
        r#"Lower bound of the gauge (a valid floating-point number; default `0`)."#
    ),
    max(
        "max",
        r#"Upper bound of the gauge (a valid floating-point number; default `1`).

Must be greater than `min`."#
    ),
    low(
        "low",
        r#"Upper bound of the "low" range (a valid floating-point number; default equal to `min`).

Values at or below this number are considered low."#
    ),
    high(
        "high",
        r#"Lower bound of the "high" range (a valid floating-point number; default equal to `max`).

Values at or above this number are considered high. Must be greater than `low`."#
    ),
    optimum(
        "optimum",
        r#"Optimal value of the gauge (a valid floating-point number).

Should lie within `min`..`max`. The user agent may style the gauge differently depending on whether the current value is below, within, or above the optimal range."#
    )
);

factory!(
    /// Create a new [`HtmlOutput`] element (`<output>`).
    output,
    HtmlOutput
);

factory!(
    /// Create a new [`HtmlProgress`] element (`<progress>`).
    progress,
    HtmlProgress
);

factory!(
    /// Create a new [`HtmlMeter`] element (`<meter>`).
    meter,
    HtmlMeter
);
