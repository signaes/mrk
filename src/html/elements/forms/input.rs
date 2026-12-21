//! forms input elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlInput,
    "input",
    all,
    type_attr(
        "type",
        r#"Type of input control.

One of:
- `hidden` (no displayed control, value sent with the form)
- `text` (default; single-line text)
- `search` (search-style text)
- `tel` (telephone number)
- `url` (absolute URL)
- `email` (email address or list)
- `password` (masked text)
- `date` (year-month-day)
- `month` (year-month)
- `week` (year-week)
- `time` (HH:MM)
- `datetime-local` (year-month-day HH:MM, no timezone)
- `number` (numeric value)
- `range` (numeric value in a slider)
- `color` (hex color)
- `checkbox` (zero or one selected)
- `radio` (one selected among a group sharing `name`)
- `file` (one or more file uploads)
- `submit` (form submission button)
- `image` (image submission button; uses `src`/`alt`)
- `reset` (form reset button)
- `button` (push button with no default behavior)

Custom values are allowed; the input is treated as `text` until the user agent recognizes the value."#
    ),
    name(
        "name",
        r#"Name of the control, submitted with the form as part of the name/value pair.

For grouped radio buttons, every button in the group shares the same `name`."#
    ),
    value(
        "value",
        r#"Current value of the control.

Sent as the value of the name/value pair on submission. For `<input type="checkbox">` and `<input type="radio">`, the value is sent only when the control is checked."#
    ),
    placeholder(
        "placeholder",
        r#"Short hint displayed inside the control when its value is empty.

Not a substitute for a `<label>`. Line breaks are not rendered."#
    ),
    maxlength(
        "maxlength",
        r#"Maximum number of characters the value may contain (a valid non-negative integer).

Applies to text-entry types: `text`, `search`, `url`, `tel`, `email`, `password`, and `textarea`."#
    ),
    minlength(
        "minlength",
        r#"Minimum number of characters required for the value to be valid (a valid non-negative integer).

Applies to the same text-entry types as `maxlength`. The form is invalid if the value is shorter."#
    ),
    pattern(
        "pattern",
        r#"Regular expression the value must match for the control to be valid.

A JavaScript-style regex without leading/trailing slashes (e.g. `[a-z]+`). Compile with anchors implied: the entire value must match."#
    ),
    size(
        "size",
        r#"Display width in characters (a valid non-negative integer; default `20`).

Sets the visible width of the control, not a limit on value length. Applies to text-entry types."#
    ),
    min(
        "min",
        r#"Lower bound for the value.

For numeric types (`number`, `range`): the minimum numeric value.
For date/time types: the minimum date/time as a valid date or time string."#
    ),
    max(
        "max",
        r#"Upper bound for the value.

For numeric types: the maximum numeric value.
For date/time types: the maximum date/time as a valid date or time string."#
    ),
    step(
        "step",
        r#"Granularity of acceptable values (a positive number or `any`).

Default is `1` for numeric types, `60` for `time`, and `1` day for date types. `any` disables the step constraint."#
    ),
    src(
        "src",
        r#"URL of an image for `<input type="image">` only.

Click coordinates are submitted as `name.x` and `name.y` query parameters. `alt` is required."#
    ),
    alt(
        "alt",
        r#"Alternative text for `<input type="image">`.

Required when `type="image"`. Describes the image for screen readers and is shown when the image cannot be loaded."#
    ),
    accept(
        "accept",
        r#"Hint for which file types are accepted by `<input type="file">`.

A comma-separated list of:
- A file extension starting with `.` (e.g. `.jpg`, `.png`)
- A valid MIME type with no extension (e.g. `image/jpeg`)
- A MIME type wildcard like `image/*`, `audio/*`, `video/*`

The browser may also offer a camera/microphone capture option by adding the `capture` attribute (not exposed here)."#
    ),
    autocomplete(
        "autocomplete",
        r#"Autofill hint for the control.

Standard tokens (case-insensitive) include:
- `on` / `off` (general autofill toggle)
- `name` (full name)
- `given-name`, `family-name`
- `email`
- `username`
- `current-password`, `new-password`
- `one-time-code`
- `organization`, `organization-title`
- `street-address`, `address-line1`, `address-line2`, `address-level1`, `address-level2`, `postal-code`, `country`, `cc-name`, `cc-number`, `cc-exp`, `cc-csc`
- `tel`, `tel-national`
- `url`
- `photo`
- `bday`, `bday-day`, `bday-month`, `bday-year`

A section name may prefix the token (e.g. `section-blue shipping street-address`)."#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the control is associated.

Allows the control to be a form participant even when not nested inside the form."#
    ),
    formaction(
        "formaction",
        r#"URL to submit the form to, overriding the form's `action` attribute.

Applies to `<input type="submit">` and `<input type="image">`."#
    ),
    formenctype(
        "formenctype",
        r#"Encoding type for form data on submission, overriding the form's `enctype` attribute.

Applies to `<input type="submit">` and `<input type="image">`. Same values as `enctype`:
- `application/x-www-form-urlencoded` (default)
- `multipart/form-data`
- `text/plain`"#
    ),
    formmethod(
        "formmethod",
        r#"HTTP method to use on submission, overriding the form's `method` attribute.

Applies to `<input type="submit">` and `<input type="image">`.

One of:
- `get`
- `post`
- `dialog` (close the containing dialog)"#
    ),
    formtarget(
        "formtarget",
        r#"Browsing context for the submission response, overriding the form's `target` attribute.

Applies to `<input type="submit">` and `<input type="image">`. Same values as `target`:
- `_self` (default)
- `_blank`
- `_parent`
- `_top`
- a navigable target name"#
    ),
    height(
        "height",
        r#"Display height in CSS pixels (a valid non-negative integer) for `<input type="image">`."#
    ),
    width(
        "width",
        r#"Display width in CSS pixels (a valid non-negative integer) for `<input type="image">`."#
    ),
    list(
        "list",
        r#"ID of a `<datalist>` element providing suggested values for the control.

The datalist is shown as a dropdown of options when the user interacts with the control. The value is not constrained to the suggestions."#
    ),
    spellcheck(
        "spellcheck",
        r#"Hint for the user agent's spell checking behavior.

One of:
- `true` (enable spell checking)
- `false` (disable spell checking)
- `default` (let the user agent decide; this is the default in HTML)

The attribute is part of the global `spellcheck` definition."#
    ),
    popovertarget(
        "popovertarget",
        r#"ID of the popover element to toggle when the button is activated.

Applies to `<input type="button">` and `<input type="reset">` and `<input type="submit">` (effectively any input acting as a button). Standardized alongside the Popover API."#
    ),
    popovertargetaction(
        "popovertargetaction",
        r#"Action the popover performs when the button is activated.

One of:
- `toggle` (default; show the popover if hidden, hide if showing)
- `show` (always show)
- `hide` (always hide)"#
    )
);

add_bool_methods!(
    HtmlInput,
    required(
        "required",
        r#"Boolean attribute. When present, the control must have a non-empty value for the form to be submitted.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    disabled(
        "disabled",
        r#"Boolean attribute. When present, the control is non-interactive and is not submitted with the form.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Disabled controls are excluded from the submitted data."#
    ),
    readonly(
        "readonly",
        r#"Boolean attribute. When present, the control is not editable but is still focusable and submitted with the form.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Applies to `text`, `search`, `url`, `tel`, `email`, `password`, `date`, `month`, `week`, `time`, `datetime-local`, and `number`."#
    ),
    checked(
        "checked",
        r#"Boolean attribute. When present, the checkbox or radio button is initially checked.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Applies to `checkbox` and `radio`."#
    ),
    autofocus(
        "autofocus",
        r#"Boolean attribute. When present, the control receives focus when the document or dialog is loaded.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Only one element per document may autofocus."#
    ),
    formnovalidate(
        "formnovalidate",
        r#"Boolean attribute. When present, the form is not validated before submission, overriding the form's `novalidate` attribute.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Applies to `<input type="submit">` and `<input type="image">`."#
    ),
    multiple(
        "multiple",
        r#"Boolean attribute. When present, the control accepts more than one value.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Applies to `email`, `file`, and `select`."#
    )
);

define_html_element!(
    HtmlButton,
    "button",
    all,
    type_attr(
        "type",
        r#"Behavior of the button.

One of:
- `submit` (default; submits the form)
- `reset` (resets the form's controls to their initial values)
- `button` (no default behavior; use with JavaScript)"#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the button is associated.

Allows the button to submit or reset a form even when not nested inside it."#
    ),
    name(
        "name",
        r#"Name of the button, submitted with the form as part of the name/value pair.

Only submitted if the button itself activated the submission."#
    ),
    value(
        "value",
        r#"Button's value, submitted with the form as part of the name/value pair when the button activates submission.

Distinct from the button's text content; sent to the server instead of the text."#
    ),
    popovertarget(
        "popovertarget",
        r#"ID of the popover element to toggle when the button is activated."#
    ),
    popovertargetaction(
        "popovertargetaction",
        r#"Action the popover performs when the button is activated.

One of:
- `toggle` (default)
- `show`
- `hide`"#
    )
);

add_bool_methods!(
    HtmlButton,
    disabled(
        "disabled",
        r#"Boolean attribute. When present, the button is non-interactive and cannot be activated.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Disabled buttons are not submitted with the form."#
    ),
    autofocus(
        "autofocus",
        r#"Boolean attribute. When present, the button receives focus when the document or dialog is loaded.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Only one element per document may autofocus."#
    )
);

factory!(
    /// Create a new [`HtmlInput`] element (`<input>`).
    input,
    HtmlInput
);

factory!(
    /// Create a new [`HtmlButton`] element (`<button>`).
    button,
    HtmlButton
);
