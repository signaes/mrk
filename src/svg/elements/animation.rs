//! Animation elements (`<animate>`, `<set>`, `<animateTransform>`,
//! `<animateMotion>`).

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgAnimate,
    "animate",
    attribute_name(
        "attributeName",
        r#"Name of the target attribute to animate (e.g. `cx`, `r`)."#
    ),
    attribute_type(
        "attributeType",
        r#"Type of the target attribute (one of `CSS`, `XML`, `auto`)."#
    ),
    from_attr(
        "from",
        r#"Initial value of the animated attribute (same type as the attribute)."#
    ),
    to_attr("to", r#"Final value of the animated attribute."#),
    by_attr(
        "by",
        r#"Relative offset added to the animated attribute's value."#
    ),
    values(
        "values",
        r#"Semicolon-separated list of values the attribute cycles through."#
    ),
    key_times(
        "keyTimes",
        r#"Semicolon-separated time fractions (0..1) matching `values`."#
    ),
    key_splines(
        "keySplines",
        r#"Bezier control points (e.g. `0.5 0 0.5 1`) matching `key_times`."#
    ),
    calc_mode(
        "calcMode",
        r#"Interpolation mode: `discrete`, `linear` (default), `paced`, `spline`."#
    ),
    dur(
        "dur",
        r#"Duration of one animation cycle (e.g. `3s`, `indefinite`)."#
    ),
    begin("begin", r#"Begin time (offset or event reference)."#),
    end("end", r#"End time."#),
    min(
        "min",
        r#"Minimum duration (advances the end time if active duration is shorter)."#
    ),
    max("max", r#"Maximum duration."#),
    restart_attr(
        "restart",
        r#"Restart behavior: `always`, `whenNotActive`, `never`."#
    ),
    repeat_count(
        "repeatCount",
        r#"Number of repetitions (a number or `indefinite`)."#
    ),
    repeat_dur(
        "repeatDur",
        r#"Total repeat duration (e.g. `5s` or `indefinite`)."#
    ),
    fill_attr(
        "fill",
        r#"Final state of the attribute: `remove` (default) or `freeze`."#
    ),
    accumulate_attr(
        "accumulate",
        r#"Accumulation mode: `none` (default) or `sum`."#
    ),
    additive_attr(
        "additive",
        r#"Additive mode: `replace` (default) or `sum`."#
    ),
    auto_reverse(
        "autoReverse",
        r#"Whether the animation plays in reverse on alternate iterations."#
    ),
    begin_offset(
        "beginOffset",
        r#"Component offset within the parent timing model."#
    )
);

define_svg_element!(
    SvgSet,
    "set",
    attribute_name("attributeName", r#"Name of the target attribute to set."#),
    attribute_type("attributeType", r#"Type of the target attribute."#),
    to_attr("to", r#"Value to set on the target attribute (required)."#),
    begin("begin", r#"Begin time."#),
    end("end", r#"End time."#),
    dur("dur", r#"Duration (defaults to `indefinite`)."#),
    fill_attr("fill", r#"Final state: `remove` or `freeze`."#)
);

define_svg_element!(
    SvgAnimateTransform,
    "animateTransform",
    attribute_name(
        "attributeName",
        r#"Name of the transform attribute to animate (one of `transform` or a transform list)."#
    ),
    attribute_type("attributeType", r#"Type of the target attribute."#),
    type_attr(
        "type",
        r#"Kind of transform to animate: `translate`, `scale`, `rotate`, `skewX`, `skewY`."#
    ),
    from_attr("from", r#"Initial transform value."#),
    to_attr("to", r#"Final transform value."#),
    by_attr("by", r#"Relative transform offset."#),
    values("values", r#"Semicolon-separated list of transform values."#),
    key_times(
        "keyTimes",
        r#"Semicolon-separated time fractions matching `values`."#
    ),
    key_splines(
        "keySplines",
        r#"Bezier control points matching `key_times`."#
    ),
    calc_mode(
        "calcMode",
        r#"Interpolation mode: `discrete`, `linear`, `paced`, `spline`."#
    ),
    dur("dur", r#"Duration of one cycle."#),
    begin("begin", r#"Begin time."#),
    end("end", r#"End time."#),
    repeat_count("repeatCount", r#"Repetition count."#),
    repeat_dur("repeatDur", r#"Total repeat duration."#),
    fill_attr("fill", r#"Final state of the transform."#),
    additive_attr(
        "additive",
        r#"Additive behavior with respect to the underlying transform."#
    ),
    accumulate_attr("accumulate", r#"Accumulation of repeated iterations."#)
);

define_svg_element!(
    SvgAnimateMotion,
    "animateMotion",
    path("path", r#"Path data describing the motion trajectory."#),
    rotate(
        "rotate",
        r#"Rotation behavior along the path: `auto`, `auto-reverse`, or a fixed angle."#
    ),
    from_attr("from", r#"Initial offset along the motion path."#),
    to_attr("to", r#"Final offset along the motion path."#),
    by_attr("by", r#"Relative offset along the motion path."#),
    dur("dur", r#"Duration of one cycle."#),
    begin("begin", r#"Begin time."#),
    end("end", r#"End time."#),
    repeat_count("repeatCount", r#"Repetition count."#),
    repeat_dur("repeatDur", r#"Total repeat duration."#),
    fill_attr("fill", r#"Final state: `remove` or `freeze`."#),
    additive_attr("additive", r#"Additive behavior."#),
    accumulate_attr("accumulate", r#"Accumulation mode."#),
    calc_mode("calcMode", r#"Interpolation mode."#),
    key_times("keyTimes", r#"Semicolon-separated time fractions."#),
    key_splines("keySplines", r#"Bezier control points."#),
    key_points(
        "keyPoints",
        r#"Distance fractions paired with `key_times` when `calc_mode=\"linear\"`."#
    )
);

factory!(
    /// Create a new [`SvgAnimate`] element (`<animate>`).
    animate,
    SvgAnimate
);
factory!(
    /// Create a new [`SvgSet`] element (`<set>`).
    set,
    SvgSet
);
factory!(
    /// Create a new [`SvgAnimateTransform`] element (`<animateTransform>`).
    animate_transform,
    SvgAnimateTransform
);
factory!(
    /// Create a new [`SvgAnimateMotion`] element (`<animateMotion>`).
    animate_motion,
    SvgAnimateMotion
);

#[cfg(test)]
mod tests;
