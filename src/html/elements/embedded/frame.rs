//! embedded frame elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlIframe,
    "iframe",
    all,
    src(
        "src",
        r#"URL of the page to embed.

Used to load a navigable into the frame. Combine with `sandbox` and `referrerpolicy` to control the embedded content's permissions."#
    ),
    srcdoc(
        "srcdoc",
        r#"Inline HTML to display as the frame's content.

Takes precedence over `src` when present. Authoring the document means authoring a complete document (with `<html>`, `<head>`, `<body>`). Use `%22` and `%23` to escape embedded quotes for safe embedding."#
    ),
    name(
        "name",
        r#"Name of the frame, used as a target for hyperlinks and forms (e.g. `<a target="myframe">`).

Must be a valid browsing-context name (a string of 1+ ASCII letters, digits, or hyphens, not starting with a digit; or one of the reserved keywords `_blank`, `_self`, `_parent`, `_top`)."#
    ),
    width(
        "width",
        r#"Rendered width of the frame in CSS pixels (a valid non-negative integer; default `300`)."#
    ),
    height(
        "height",
        r#"Rendered height of the frame in CSS pixels (a valid non-negative integer; default `150`)."#
    ),
    loading(
        "loading",
        r#"Hint for when the user agent should begin loading the frame.

One of:
- `eager` (default; load immediately)
- `lazy` (defer until near the viewport)"#
    ),
    referrerpolicy(
        "referrerpolicy",
        r#"Referrer policy for the iframe request.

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
    sandbox(
        "sandbox",
        r#"Permissions policy for the frame's content.

A space-separated list of sandbox tokens. Each token re-enables a feature that is otherwise restricted in the sandbox:
- `allow-downloads`
- `allow-forms`
- `allow-modals`
- `allow-orientation-lock`
- `allow-pointer-lock`
- `allow-popups`
- `allow-popups-to-escape-sandbox`
- `allow-presentation`
- `allow-same-origin`
- `allow-scripts`
- `allow-top-navigation`
- `allow-top-navigation-by-user-activation`
- `allow-top-navigation-to-custom-protocols`

If the attribute is absent (or empty), the frame is fully sandboxed: same-origin is denied, scripts cannot run, and forms cannot be submitted."#
    ),
    allow(
        "allow",
        r#"Permissions Policy feature allowlist for the embedded document.

A semicolon-separated list of `feature-name 'src'` (or `feature-name 'src' 'src'` for multiple origins) entries:
- `accelerometer`
- `ambient-light-sensor`
- `autoplay`
- `battery`
- `camera`
- `display-capture`
- `document-domain`
- `encrypted-media`
- `execution-while-not-rendered`
- `execution-while-out-of-viewport`
- `fullscreen`
- `gamepad`
- `geolocation`
- `gyroscope`
- `hid`
- `identity-credentials-get`
- `idle-detection`
- `local-fonts`
- `magnetometer`
- `microphone`
- `midi`
- `otp-credentials`
- `payment`
- `picture-in-picture`
- `publickey-credentials-create`
- `publickey-credentials-get`
- `screen-wake-lock`
- `serial`
- `speaker-selection`
- `storage-access`
- `usb`
- `web-share`
- `window-management`
- `xr-spatial-tracking`

Example: `camera 'self'; microphone https://other.example`."#
    ),
    csp(
        "csp",
        r#"Content Security Policy applied to the embedded document.

A Content Security Policy string (the same syntax as an HTTP `Content-Security-Policy` header). The policy is enforced in addition to any other policy the document is delivered with."#
    )
);

add_bool_methods!(
    HtmlIframe,
    allowfullscreen(
        "allowfullscreen",
        r#"Boolean attribute. When present, allows the embedded document to call `requestFullscreen()`.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. The Permissions Policy `allow="fullscreen"` attribute is the modern replacement."#
    ),
    credentialless(
        "credentialless",
        r#"Boolean attribute. When present, the iframe loads without any user credentials, cookies, or storage sent with requests. The origin is anonymized so it cannot be used to access cross-origin partitioned storage.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

define_html_element!(
    HtmlEmbed,
    "embed",
    all,
    src(
        "src",
        r#"URL of the embedded resource.

The type of the resource is determined by the optional `type` attribute."#
    ),
    type_attr(
        "type",
        r#"MIME type of the embedded resource (e.g. `application/pdf`, `image/svg+xml`).

Used to select a plugin; the resource at `src` is rendered with a plugin matching this type."#
    ),
    width(
        "width",
        r#"Display width in CSS pixels (a valid non-negative integer)."#
    ),
    height(
        "height",
        r#"Display height in CSS pixels (a valid non-negative integer)."#
    )
);

define_html_element!(
    HtmlObject,
    "object",
    all,
    data(
        "data",
        r#"URL of the resource.

Specify a `type` attribute when the type cannot be inferred reliably from the URL, to help the user agent pick a plugin before fetching."#
    ),
    type_attr(
        "type",
        r#"MIME type of the resource referenced by `data`.

Used to help the user agent select a plugin without downloading the resource first."#
    ),
    name(
        "name",
        r#"Name of the object, submitted with the form as part of the name/value pair.

Used for form-associated objects."#
    ),
    form(
        "form",
        r#"ID of the `<form>` element to associate this object with.

Allows `<object>` to participate in form submission even when not nested inside the form."#
    ),
    width(
        "width",
        r#"Display width in CSS pixels (a valid non-negative integer)."#
    ),
    height(
        "height",
        r#"Display height in CSS pixels (a valid non-negative integer)."#
    )
);

factory!(
    /// Create a new [`HtmlIframe`] element (`<iframe>`).
    iframe,
    HtmlIframe
);

factory!(
    /// Create a new [`HtmlEmbed`] element (`<embed>`).
    embed,
    HtmlEmbed
);

factory!(
    /// Create a new [`HtmlObject`] element (`<object>`).
    object,
    HtmlObject
);
