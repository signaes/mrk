//! forms select elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlSelect,
    "select",
    all,
    name(
        "name",
        r#"Name of the control, submitted with the form as part of the name/value pair."#
    ),
    size(
        "size",
        r#"Number of visible options (a valid non-negative integer; default `1` if `multiple` is absent, `4` if present).

When greater than 1 the control is rendered as a list box."#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the control is associated."#
    )
);

add_bool_methods!(
    HtmlSelect,
    required(
        "required",
        r#"Boolean attribute. When present, a non-disabled option must be selected for the form to be valid.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. An empty selection is invalid."#
    ),
    disabled(
        "disabled",
        r#"Boolean attribute. When present, the control is non-interactive and not submitted.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    multiple(
        "multiple",
        r#"Boolean attribute. When present, more than one option may be selected.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Browsers typically render a list box when set."#
    ),
    autofocus(
        "autofocus",
        r#"Boolean attribute. When present, the control receives focus when the document or dialog is loaded.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

define_html_element!(HtmlDatalist, "datalist", no_aria);

define_html_element!(
    HtmlOptgroup,
    "optgroup",
    all,
    label(
        "label",
        r#"User-visible label for the group of options.

Required. Browsers render it as a non-selectable group heading."#
    )
);

add_bool_methods!(
    HtmlOptgroup,
    disabled(
        "disabled",
        r#"Boolean attribute. When present, all options in the group are non-interactive and not selectable.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

define_html_element!(
    HtmlOption,
    "option",
    all,
    label(
        "label",
        r#"User-visible label for the option.

If absent, the text content of the option element is used. Used in the rendered list (rather than the value sent on submission)."#
    ),
    value(
        "value",
        r#"Value submitted with the form when this option is selected.

If absent, the text content of the option element is submitted instead."#
    )
);

add_bool_methods!(
    HtmlOption,
    disabled(
        "disabled",
        r#"Boolean attribute. When present, the option is non-interactive and not selectable.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    selected(
        "selected",
        r#"Boolean attribute. When present, the option is initially selected.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. In a single-select list, this deselects any previously selected option."#
    )
);

define_html_element!(
    HtmlTextarea,
    "textarea",
    all,
    name(
        "name",
        r#"Name of the control, submitted with the form as part of the name/value pair."#
    ),
    rows(
        "rows",
        r#"Visible height in lines of text (a valid non-negative integer; default `2`).

The textarea scrolls when content exceeds this height."#
    ),
    cols(
        "cols",
        r#"Visible width in characters (a valid non-negative integer; default `20`).

The textarea wraps when content exceeds this width, depending on `wrap`."#
    ),
    placeholder(
        "placeholder",
        r#"Short hint displayed inside the control when its value is empty.

Not a substitute for a `<label>`. Line breaks are not rendered."#
    ),
    maxlength(
        "maxlength",
        r#"Maximum number of characters the value may contain (a valid non-negative integer)."#
    ),
    minlength(
        "minlength",
        r#"Minimum number of characters required for the value to be valid (a valid non-negative integer)."#
    ),
    autocomplete(
        "autocomplete",
        r#"Autofill hint for the control.

Same token set as the `autocomplete` attribute on `<input>`: standard tokens like `on`, `off`, `name`, `email`, `street-address`, `postal-code`, etc."#
    ),
    wrap(
        "wrap",
        r#"Line wrapping behavior of the submitted value.

One of:
- `soft` (default; visual wrap only, no line breaks sent)
- `hard` (visual wrap and `CR LF` line breaks inserted at wrap points; the `cols` attribute is required)"#
    ),
    form_attr(
        "form",
        r#"ID of the `<form>` element with which the control is associated."#
    ),
    spellcheck(
        "spellcheck",
        r#"Hint for the user agent's spell checking behavior.

One of:
- `true` (enable spell checking)
- `false` (disable spell checking)
- `default` (let the user agent decide)"#
    )
);

add_bool_methods!(
    HtmlTextarea,
    required(
        "required",
        r#"Boolean attribute. When present, the value must be non-empty for the form to be valid.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    disabled(
        "disabled",
        r#"Boolean attribute. When present, the control is non-interactive and not submitted.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    readonly(
        "readonly",
        r#"Boolean attribute. When present, the control is not editable but is still focusable and submitted with the form.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    autofocus(
        "autofocus",
        r#"Boolean attribute. When present, the control receives focus when the document or dialog is loaded.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

factory!(
    /// Create a new [`HtmlSelect`] element (`<select>`).
    select,
    HtmlSelect
);

factory!(
    /// Create a new [`HtmlDatalist`] element (`<datalist>`).
    datalist,
    HtmlDatalist
);

factory!(
    /// Create a new [`HtmlOptgroup`] element (`<optgroup>`).
    optgroup,
    HtmlOptgroup
);

factory!(
    /// Create a new [`HtmlOption`] element (`<option>`).
    option,
    HtmlOption
);

factory!(
    /// Create a new [`HtmlTextarea`] element (`<textarea>`).
    textarea,
    HtmlTextarea
);
