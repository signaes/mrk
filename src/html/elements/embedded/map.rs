//! embedded map elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlMap,
    "map",
    no_aria,
    name(
        "name",
        r##"Name of the image map.

Referenced by `usemap` on an `<img>` or `<object>` with a leading `#` (e.g. `usemap="#nav-map"`). The name must be unique and not empty."##
    )
);

define_html_element!(
    HtmlArea,
    "area",
    all,
    alt(
        "alt",
        r#"Alternative text for the area.

Required when `href` is present; describes the link's destination for screen readers and is shown when the image cannot be loaded."#
    ),
    coords(
        "coords",
        r#"Coordinates of the area, expressed as a comma-separated list of integers.

The number and meaning of the values depends on the `shape` attribute:
- `rect`: `x1, y1, x2, y2` (in CSS pixels from the image origin)
- `circle`: `x, y, radius`
- `poly`: `x1, y1, x2, y2, ..., xn, yn` (at least 6 values)
- `default`: the entire image; no coordinates"#
    ),
    shape(
        "shape",
        r#"Shape of the clickable area.

One of:
- `rect` (rectangle; default)
- `circle`
- `poly` (polygon)
- `default` (the entire image beyond any other `<area>`)"#
    ),
    href(
        "href",
        r#"URL the area links to.

If absent, the area is "dead" (no link)."#
    ),
    target(
        "target",
        r#"Browsing context for the link.

One of:
- `_self` (default)
- `_blank`
- `_parent`
- `_top`
- a navigable target name"#
    ),
    rel(
        "rel",
        r#"Relationship between the current document and the linked resource.

A space-separated list of link types. Common values:
- `alternate`
- `author`
- `bookmark`
- `external`
- `help`
- `license`
- `next`
- `nofollow`
- `noopener`
- `noreferrer`
- `prev`
- `search`
- `tag`

`noopener` and `noreferrer` are recommended for `target="_blank"`."#
    ),
    ping(
        "ping",
        r#"Space-separated list of URLs to ping with a `POST` request when the link is followed.

Used for click-through tracking. The pings are sent in the background, do not block navigation, and are subject to referrer policy."#
    ),
    referrerpolicy(
        "referrerpolicy",
        r#"Referrer policy for the request.

One of:
- `no-referrer`
- `no-referrer-when-downgrade`
- `same-origin`
- `origin`
- `strict-origin`
- `origin-when-cross-origin`
- `strict-origin-when-cross-origin`
- `unsafe-url`"#
    ),
    media(
        "media",
        r#"Media query for which the link applies (e.g. `screen`, `print`).

Accepts any valid media query list."#
    )
);

add_bool_methods!(
    HtmlArea,
    download(
        "download",
        r#"If present, the linked resource is downloaded instead of being navigated to. The value, if provided, is the suggested file name.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. When a non-empty value is provided, it suggests a default filename for the download."#
    )
);

factory!(
    /// Create a new [`HtmlMap`] element (`<map>`).
    map,
    HtmlMap
);

factory!(
    /// Create a new [`HtmlArea`] element (`<area>`).
    area,
    HtmlArea
);
