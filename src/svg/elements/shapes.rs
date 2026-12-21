//! Shape elements: `<circle>`, `<ellipse>`, `<line>`, `<polyline>`,
//! `<polygon>`, `<rect>`, `<path>`.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgCircle,
    "circle",
    cx(
        "cx",
        r#"X coordinate of the circle's center in user coordinates."#
    ),
    cy(
        "cy",
        r#"Y coordinate of the circle's center in user coordinates."#
    ),
    r("r", r#"Radius of the circle (a non-negative `<length>`)."#),
    path_length(
        "pathLength",
        r#"Author-specified total circumference of the circle."#
    )
);

define_svg_element!(
    SvgEllipse,
    "ellipse",
    cx("cx", r#"X coordinate of the ellipse's center."#),
    cy("cy", r#"Y coordinate of the ellipse's center."#),
    rx(
        "rx",
        r#"X-radius of the ellipse (a non-negative `<length>`)."#
    ),
    ry(
        "ry",
        r#"Y-radius of the ellipse (a non-negative `<length>`)."#
    ),
    path_length(
        "pathLength",
        r#"Author-specified circumference of the ellipse."#
    )
);

define_svg_element!(
    SvgLine,
    "line",
    x1("x1", r#"X coordinate of the line's start point."#),
    y1("y1", r#"Y coordinate of the line's start point."#),
    x2("x2", r#"X coordinate of the line's end point."#),
    y2("y2", r#"Y coordinate of the line's end point."#),
    path_length(
        "pathLength",
        r#"Author-specified total length of the line."#
    )
);

define_svg_element!(
    SvgPolyline,
    "polyline",
    points(
        "points",
        r#"Space- or comma-separated list of points making up the polyline."#
    ),
    path_length(
        "pathLength",
        r#"Author-specified total length of the polyline."#
    )
);

define_svg_element!(
    SvgPolygon,
    "polygon",
    points(
        "points",
        r#"Space- or comma-separated list of points making up the polygon."#
    ),
    path_length(
        "pathLength",
        r#"Author-specified total length of the polygon's perimeter."#
    )
);

define_svg_element!(
    SvgRect,
    "rect",
    x("x", r#"X coordinate of the rectangle's left edge."#),
    y("y", r#"Y coordinate of the rectangle's top edge."#),
    width(
        "width",
        r#"Width of the rectangle (a non-negative `<length>`)."#
    ),
    height(
        "height",
        r#"Height of the rectangle (a non-negative `<length>`)."#
    ),
    rx(
        "rx",
        r#"X-radius of the ellipse used to round corners (default: 0)."#
    ),
    ry(
        "ry",
        r#"Y-radius of the ellipse used to round corners (default: 0)."#
    ),
    path_length(
        "pathLength",
        r#"Author-specified perimeter length of the rectangle."#
    )
);

define_svg_element!(
    SvgPath,
    "path",
    d("d", r#"Path data defining the shape's outline."#),
    path_length(
        "pathLength",
        r#"Author-specified total length of the path."#
    )
);

factory!(
    /// Create a new [`SvgCircle`] element (`<circle>`).
    circle,
    SvgCircle
);
factory!(
    /// Create a new [`SvgEllipse`] element (`<ellipse>`).
    ellipse,
    SvgEllipse
);
factory!(
    /// Create a new [`SvgLine`] element (`<line>`).
    line,
    SvgLine
);
factory!(
    /// Create a new [`SvgPolyline`] element (`<polyline>`).
    polyline,
    SvgPolyline
);
factory!(
    /// Create a new [`SvgPolygon`] element (`<polygon>`).
    polygon,
    SvgPolygon
);
factory!(
    /// Create a new [`SvgRect`] element (`<rect>`).
    rect,
    SvgRect
);
factory!(
    /// Create a new [`SvgPath`] element (`<path>`).
    path,
    SvgPath
);

#[cfg(test)]
mod tests;
