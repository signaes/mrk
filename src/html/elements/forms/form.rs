//! forms form elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlForm,
    "form",
    all,
    action(
        "action",
        r#"URL to which the form will be submitted.

If omitted, the form is submitted to the current document URL."#
    ),
    method(
        "method",
        r#"HTTP method to use when submitting the form.

One of:
- `get` (default; encoded into the URL as a query string)
- `post` (sent in the request body)
- `dialog` (closes the containing `<dialog>` and submits the form, but does not submit in the usual sense)

Tokens are case-insensitive."#
    ),
    enctype(
        "enctype",
        r#"Encoding type for form data when `method="post"`.

One of:
- `application/x-www-form-urlencoded` (default)
- `multipart/form-data` (required when uploading files via `<input type="file">`)
- `text/plain` (not recommended; not interoperable)"#
    ),
    target(
        "target",
        r#"Browsing context in which to display the form submission response.

One of:
- `_self` (default)
- `_blank`
- `_parent`
- `_top`
- a navigable target name"#
    ),
    autocomplete(
        "autocomplete",
        r#"Whether the user agent is allowed to autofill the form's controls.

One of:
- `on` (allow autofill; default)
- `off` (do not allow autofill)"#
    ),
    name(
        "name",
        r#"Name of the form.

Used to identify the form in the document; also exposed on `document.forms`."#
    ),
    accept_charset(
        "accept-charset",
        r#"Space- and/or comma-separated list of character encodings the server accepts.

Example: `UTF-8 ISO-8859-1`. UTF-8 is implied; the attribute is rarely used in practice."#
    ),
    rel(
        "rel",
        r#"Relationship between the current document and the form's submission target.

A space-separated list of link types. Currently meaningful for forms whose submission navigates to a URL (e.g. `opener`, `noopener`, `noreferrer`)."#
    )
);

add_bool_methods!(
    HtmlForm,
    novalidate(
        "novalidate",
        r#"Boolean attribute. When present, the form is not validated before submission.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

define_html_element!(
    HtmlLabel,
    "label",
    all,
    for_attr(
        "for",
        r#"ID of the form control with which the label is associated.

The label's activation (click, focus) targets the labeled control. Exactly one labeled control per label."#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element the label is associated with.

Used when the label is not a descendant of its form."#
    )
);

define_html_element!(
    HtmlFieldset,
    "fieldset",
    all,
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the fieldset is associated."#
    ),
    name(
        "name",
        r#"Name of the fieldset.

Submitted with the form as part of the name/value pair only if the fieldset is the form's first `<fieldset>` ancestor of an element being submitted."#
    )
);

add_bool_methods!(
    HtmlFieldset,
    disabled(
        "disabled",
        r#"Boolean attribute. When present, all form controls in the fieldset are disabled (matching the effect of setting `disabled` on each one).

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. The descendant controls are excluded from submission."#
    )
);

define_html_element!(HtmlLegend, "legend", all);

factory!(
    /// Create a new [`HtmlForm`] element (`<form>`).
    form,
    HtmlForm
);

factory!(
    /// Create a new [`HtmlLabel`] element (`<label>`).
    label,
    HtmlLabel
);

factory!(
    /// Create a new [`HtmlFieldset`] element (`<fieldset>`).
    fieldset,
    HtmlFieldset
);

factory!(
    /// Create a new [`HtmlLegend`] element (`<legend>`).
    legend,
    HtmlLegend
);
