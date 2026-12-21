//! Grouping elements (lists, paragraphs, blockquotes, etc.).

use super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(HtmlP, "p", all);
define_html_element!(HtmlHr, "hr", all);
define_html_element!(
    HtmlPre,
    "pre",
    all,
    tabindex(
        "tabindex",
        r#"Tab navigation order for the element.

A valid integer. Negative values remove the element from the tab order. This is a global attribute; included here for convenience on `<pre>`."#
    ),
    wrap(
        "wrap",
        r#"Legacy hint for how text in the element is wrapped.

The WHATWG HTML Living Standard does not list this attribute on `<pre>`. It is preserved here for compatibility with older documents. Use CSS `white-space` for new code."#
    ),
    name(
        "name",
        r#"Legacy attribute on `<pre>`. Not part of current HTML.

Previously used to associate a name with the element. Use `id` instead."#
    ),
    cols(
        "cols",
        r#"Legacy attribute on `<pre>`. Not part of current HTML.

Previously specified the preferred column count. Use CSS `width`/`max-width` instead."#
    )
);
add_bool_methods!(
    HtmlPre,
    autofocus(
        "autofocus",
        r#"Boolean attribute. When present, the element receives focus when the document or dialog is loaded.

This is a global boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Only one element per document may autofocus."#
    )
);
define_html_element!(
    HtmlBlockquote,
    "blockquote",
    all,
    cite(
        "cite",
        r#"URL of the source being quoted or referenced.

May be a citation for a journalistic-style block quote, a link to the source article, or a reference to a person whose words are quoted."#
    )
);
define_html_element!(
    HtmlOl,
    "ol",
    all,
    type_attr(
        "type",
        r#"Kind of marker used to label each list item.

One of:
- `1` (decimal numbers; default)
- `a` (lowercase ASCII letters: `a`, `b`, `c`, ...)
- `A` (uppercase ASCII letters: `A`, `B`, `C`, ...)
- `i` (lowercase Roman numerals: `i`, `ii`, `iii`, ...)
- `I` (uppercase Roman numerals: `I`, `II`, `III`, ...)

For new content, prefer the CSS `list-style-type` property. This attribute is supported for legacy reasons."#
    ),
    start(
        "start",
        r#"Starting ordinal value for the list (a valid integer; default `1`).

Together with `type` and `reversed`, controls the rendered sequence."#
    )
);
add_bool_methods!(
    HtmlOl,
    reversed(
        "reversed",
        r#"Boolean attribute. When present, the list is rendered in descending order (the `start` value is treated as the highest number).

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);
define_html_element!(HtmlUl, "ul", all);
define_html_element!(HtmlMenu, "menu", all);
define_html_element!(
    HtmlLi,
    "li",
    all,
    value(
        "value",
        r#"Override the ordinal value of this list item (a valid integer).

Applies only when the parent is an `<ol>`. The next items continue counting from this value."#
    )
);
define_html_element!(HtmlDl, "dl", all);
define_html_element!(HtmlDt, "dt", all);
define_html_element!(HtmlDd, "dd", all);
define_html_element!(HtmlFigure, "figure", all);
define_html_element!(HtmlFigcaption, "figcaption", all);
define_html_element!(HtmlDiv, "div", all);

factory!(
    /// Create a new [`HtmlP`] element (`<p>`).
    p,
    HtmlP
);
factory!(
    /// Create a new [`HtmlHr`] element (`<hr>`).
    hr,
    HtmlHr
);
factory!(
    /// Create a new [`HtmlPre`] element (`<pre>`).
    pre,
    HtmlPre
);
factory!(
    /// Create a new [`HtmlBlockquote`] element (`<blockquote>`).
    blockquote,
    HtmlBlockquote
);
factory!(
    /// Create a new [`HtmlOl`] element (`<ol>`).
    ol,
    HtmlOl
);
factory!(
    /// Create a new [`HtmlUl`] element (`<ul>`).
    ul,
    HtmlUl
);
factory!(
    /// Create a new [`HtmlMenu`] element (`<menu>`).
    menu,
    HtmlMenu
);
factory!(
    /// Create a new [`HtmlLi`] element (`<li>`).
    li,
    HtmlLi
);
factory!(
    /// Create a new [`HtmlDl`] element (`<dl>`).
    dl,
    HtmlDl
);
factory!(
    /// Create a new [`HtmlDt`] element (`<dt>`).
    dt,
    HtmlDt
);
factory!(
    /// Create a new [`HtmlDd`] element (`<dd>`).
    dd,
    HtmlDd
);
factory!(
    /// Create a new [`HtmlFigure`] element (`<figure>`).
    figure,
    HtmlFigure
);
factory!(
    /// Create a new [`HtmlFigcaption`] element (`<figcaption>`).
    figcaption,
    HtmlFigcaption
);
factory!(
    /// Create a new [`HtmlDiv`] element (`<div>`).
    div,
    HtmlDiv
);

#[cfg(test)]
mod tests;
