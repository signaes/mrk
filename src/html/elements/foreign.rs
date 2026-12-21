//! Foreign content elements (`<math>`, `<svg>`).

use super::macros::{define_html_element, factory};

define_html_element!(HtmlMath, "math", all);
define_html_element!(
    HtmlSvg,
    "svg",
    no_aria,
    width(
        "width",
        r#"Width of the rendered region of the SVG.

A length, either a number (interpreted as user-space units) or a CSS length string with a unit (e.g. `100`, `100px`, `50%`)."#
    ),
    height(
        "height",
        r#"Height of the rendered region of the SVG.

A length, either a number (interpreted as user-space units) or a CSS length string with a unit (e.g. `100`, `100px`, `50%`)."#
    ),
    view_box(
        "viewBox",
        r#"Position and size of the SVG viewport in user space, as four space-separated numbers: `min-x min-y width height` (e.g. `0 0 100 100`).

Sets the coordinate system the SVG content is drawn against. Emitted as the spec-correct camelCase `viewBox`."#
    ),
    preserve_aspect_ratio(
        "preserveAspectRatio",
        r#"How to scale the SVG content if the aspect ratio of `viewBox` differs from the aspect ratio of the rendered region.

Emitted as the spec-correct camelCase `preserveAspectRatio`.

A space-separated combination of two values:
- An alignment: `none`, `xMinYMin`, `xMidYMin`, `xMaxYMin`, `xMinYMid`, `xMidYMid` (default), `xMaxYMid`, `xMinYMax`, `xMidYMax`, `xMaxYMax`
- A meet-or-slice keyword: `meet` (default; preserve aspect ratio, fit inside viewport) or `slice` (preserve aspect ratio, cover viewport)"#
    ),
    xmlns(
        "xmlns",
        r#"XML namespace declaration for SVG.

The standard value is `http://www.w3.org/2000/svg`. Required when the SVG is serialized as standalone XML; not needed when inlined in HTML, which infers the SVG namespace."#
    ),
    version(
        "version",
        r#"SVG language version.

Legacy attribute; was required in SVG 1.1 to identify the version of the SVG language in use. SVG 2 dropped the requirement and the attribute is no longer needed. If present, the standard value is `1.1`."#
    )
);

factory!(
    /// Create a new [`HtmlMath`] element (`<math>`).
    math,
    HtmlMath
);
factory!(
    /// Create a new [`HtmlSvg`] element (`<svg>`).
    svg,
    HtmlSvg
);

#[cfg(test)]
mod tests;
