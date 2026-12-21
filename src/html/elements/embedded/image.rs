//! embedded image elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(HtmlPicture, "picture", aria_hidden_only);

define_html_element!(
    HtmlSource,
    "source",
    no_aria,
    type_attr(
        "type",
        r#"MIME type of the resource.

For `<source>` inside `<picture>`: a MIME type or `image/*` wildcard, used to filter matching images.
For `<source>` inside `<video>` or `<audio>`: a MIME type with optional codecs (e.g. `video/mp4; codecs="avc1.42E01E"`)."#
    ),
    media(
        "media",
        r#"Media query list (e.g. `screen`, `(min-width: 800px)`).

For `<picture>` sources: matches the user's environment. The first matching source is selected.
For media sources: informational; not all browsers apply it.

Accepts any valid media query list."#
    ),
    src(
        "src",
        r#"URL of the resource.

For `<picture>`: typically combined with `srcset` and `sizes` via the `srcset`/`sizes` attributes rather than `src`.
For `<video>` / `<audio>`: the source media URL."#
    ),
    srcset(
        "srcset",
        r#"Source set for responsive images.

Comma-separated list of `<url> <descriptor>` pairs. Each entry may use width descriptors (`small.webp 480w`) or pixel-density descriptors (`small.webp 1x, large.webp 2x`).

Used with `sizes` to select a source for the current viewport."#
    ),
    sizes(
        "sizes",
        r#"Sizes for the responsive image source set.

Comma-separated list of media-condition / source-size pairs (e.g. `(max-width: 600px) 100vw, 50vw`). Describes the intended display width of the image for the user agent to pick a source from `srcset`."#
    ),
    width(
        "width",
        r#"Display width of the image in CSS pixels (a valid non-negative integer).

For `<picture>` and `<source>`, the `width` attribute is a hint."#
    ),
    height(
        "height",
        r#"Display height of the image in CSS pixels (a valid non-negative integer).

For `<picture>` and `<source>`, the `height` attribute is a hint."#
    )
);

define_html_element!(
    HtmlImg,
    "img",
    all,
    src(
        "src",
        r#"URL of the image to embed.

Required for image fetches. A data URL or blob URL is also allowed."#
    ),
    alt(
        "alt",
        r#"Alternative text describing the image, used by screen readers, search engines, and shown when the image cannot be loaded.

Must be a non-empty string for `<img>` (except in a small set of decorative cases where `alt=""` is intentional). For images that contain text, the text should be included."#
    ),
    width(
        "width",
        r#"Rendered width of the image in CSS pixels (a valid non-negative integer).

Affects the image's intrinsic size and the aspect ratio used to reserve layout space before the image loads."#
    ),
    height(
        "height",
        r#"Rendered height of the image in CSS pixels (a valid non-negative integer).

Affects the image's intrinsic size and the aspect ratio used to reserve layout space before the image loads."#
    ),
    loading(
        "loading",
        r#"Hint for when the user agent should begin loading the image.

One of:
- `eager` (default; load immediately)
- `lazy` (defer until the image is near the viewport)"#
    ),
    decoding(
        "decoding",
        r#"Hint for how the user agent should decode the image.

One of:
- `sync` (decode synchronously, blocking other work)
- `async` (decode asynchronously)
- `auto` (no preference; user-agent decides)"#
    ),
    fetchpriority(
        "fetchpriority",
        r#"Hint for the relative fetch priority of the image request.

One of:
- `high`
- `low`
- `auto` (default)"#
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
    sizes(
        "sizes",
        r#"Sizes for the responsive image source set.

Comma-separated list of media-condition / source-size pairs (e.g. `(max-width: 600px) 100vw, 50vw`)."#
    ),
    srcset(
        "srcset",
        r#"Source set for responsive images.

Comma-separated list of `<url> <descriptor>` pairs (e.g. `small.webp 480w, large.webp 1080w`)."#
    ),
    crossorigin(
        "crossorigin",
        r#"CORS setting for the image request.

One of:
- `anonymous`
- `use-credentials`

Required for canvas pixel access to images from foreign origins."#
    ),
    usemap(
        "usemap",
        r#"Name of the `<map>` element to associate with this image, prefixed with `#` (e.g. `#nav-map`).

The referenced `<map>` defines clickable regions via `<area>` children."#
    )
);

add_bool_methods!(
    HtmlImg,
    ismap(
        "ismap",
        r#"Boolean attribute. When present, the image is a server-side image map: clicks submit the click coordinates as query parameters on the parent `<a>`'s href.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

factory!(
    /// Create a new [`HtmlPicture`] element (`<picture>`).
    picture,
    HtmlPicture
);

factory!(
    /// Create a new [`HtmlSource`] element (`<source>`).
    source,
    HtmlSource
);

factory!(
    /// Create a new [`HtmlImg`] element (`<img>`).
    img,
    HtmlImg
);
