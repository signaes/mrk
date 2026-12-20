//! Declarative `html!` and `svg!` macro implementation helpers.

/// Implementation detail of [`html!`](macro@crate::html) and
/// [`svg!`](macro@crate::svg). Expands one element (tag + attributes +
/// children) into its typed wrapper from the given factory module
/// (`$crate::html` or `$crate::svg`). Not public API — it is `#[macro_export]`ed only so the expansion of the user-facing macro can reach it. Calling it directly is unsupported: its grammar and generated code may change in any release.
///
/// Attribute keys may contain dashes (`data-value`, `aria-label`): each
/// key is rebuilt into a string with the builtin `concat!`/`stringify!`
/// macros, so no external crate is needed. Attributes without a value
/// (`disabled`, `checked`) are emitted as boolean attributes.
#[doc(hidden)]
#[macro_export]
macro_rules! __mrk_markup {
    ($module:path, $tag:ident ( $($attrs:tt)* ) {}) => {{
        use $module as m;
        let e = m::$tag();
        let e = $crate::__mrk_markup_attrs!(e, $($attrs)*);
        e.set_children(::std::vec::Vec::<$crate::Node>::new())
    }};
    ($module:path, $tag:ident ( $($attrs:tt)* ) { $($children:tt)+ }) => {{
        use $module as m;
        let e = m::$tag();
        let e = $crate::__mrk_markup_attrs!(e, $($attrs)*);
        let e = e.set_children({
            let mut v: ::std::vec::Vec<$crate::Node> = ::std::vec::Vec::new();
            $crate::__mrk_markup_children!(v, $module, $($children)*);
            v
        });
        e
    }};
    ($module:path, $tag:ident ( $($attrs:tt)* )) => {{
        use $module as m;
        let e = m::$tag();
        let e = $crate::__mrk_markup_attrs!(e, $($attrs)*);
        e
    }};
}

/// Implementation detail of [`html!`](macro@crate::html) and
/// [`svg!`](macro@crate::svg). Munches the attribute token list, building up
/// the element’s attribute list. Distinguishes key-value attributes
/// (`key = "value"`, `key = { expr }`) from boolean attributes (`key`
/// alone) using arm order: the value arms are tried first.
///
/// Interpolated values (`key = { expr }`) accept anything
/// `Into<AttributeValue>` (`&'static str`, `String`, `Cow`). Not public
/// API — it is `#[macro_export]`ed only so the expansion of the
/// user-facing macro can reach it. Calling it directly is unsupported:
/// its grammar and generated code may change in any release.
#[doc(hidden)]
#[macro_export]
macro_rules! __mrk_markup_attrs {
    ($e:ident,) => { $e };
    ($e:ident, $key:ident = $val:literal $($rest:tt)*) => {{
        let $e = $e.attr(::std::stringify!($key), $val);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident $(- $krest:ident)* = $val:literal $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key) $(, "-", ::std::stringify!($krest))*
        );
        let $e = $e.attr(key, $val);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident = { $val:expr } $($rest:tt)*) => {{
        let $e = $e.attr(::std::stringify!($key), $val);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident $(- $krest:ident)* = { $val:expr } $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key) $(, "-", ::std::stringify!($krest))*
        );
        let $e = $e.attr(key, $val);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident - $k1:ident - $k2:ident - $k3:ident - $k4:ident $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key), "-", ::std::stringify!($k1), "-",
            ::std::stringify!($k2), "-", ::std::stringify!($k3), "-",
            ::std::stringify!($k4)
        );
        let $e = $e.bool_attr(key);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident - $k1:ident - $k2:ident - $k3:ident $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key), "-", ::std::stringify!($k1), "-",
            ::std::stringify!($k2), "-", ::std::stringify!($k3)
        );
        let $e = $e.bool_attr(key);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident - $k1:ident - $k2:ident $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key), "-", ::std::stringify!($k1), "-",
            ::std::stringify!($k2)
        );
        let $e = $e.bool_attr(key);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident - $k1:ident $($rest:tt)*) => {{
        let key = ::std::concat!(
            ::std::stringify!($key), "-", ::std::stringify!($k1)
        );
        let $e = $e.bool_attr(key);
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
    ($e:ident, $key:ident $($rest:tt)*) => {{
        let $e = $e.bool_attr(::std::stringify!($key));
        $crate::__mrk_markup_attrs!($e, $($rest)*)
    }};
}

/// Implementation detail of [`html!`](macro@crate::html) and
/// [`svg!`](macro@crate::svg). Munches a child token list, pushing each child
/// into the `Vec<Node>` accumulator `$v`. Not public API — it is `#[macro_export]`ed only so the expansion of the user-facing macro can reach it. Calling it directly is unsupported: its grammar and generated code may change in any release.
///
/// Arm order matters: braced element children must be tried before the
/// bare (leaf/void) element arm, which in turn precedes the `{ expr }`
/// interpolation arm and the text-literal arm. An interpolated child is
/// anything `Into<Node>` (`String`/`&str` become escaped text nodes).
#[doc(hidden)]
#[macro_export]
macro_rules! __mrk_markup_children {
    ($v:ident, $module:path,) => {};
    ($v:ident, $module:path, $tag:ident ( $($attrs:tt)* ) { $($children:tt)* } $($rest:tt)*) => {{
        $v.push($crate::Node::from(
            $crate::__mrk_markup!($module, $tag ( $($attrs)* ) { $($children)* }),
        ));
        $crate::__mrk_markup_children!($v, $module, $($rest)*);
    }};
    ($v:ident, $module:path, $tag:ident ( $($attrs:tt)* ) $($rest:tt)*) => {{
        $v.push($crate::Node::from(
            $crate::__mrk_markup!($module, $tag ( $($attrs)* )),
        ));
        $crate::__mrk_markup_children!($v, $module, $($rest)*);
    }};
    ($v:ident, $module:path, { $e:expr } $($rest:tt)*) => {{
        $v.push(<_ as ::std::convert::Into<$crate::Node>>::into($e));
        $crate::__mrk_markup_children!($v, $module, $($rest)*);
    }};
    ($v:ident, $module:path, $text:literal $($rest:tt)*) => {{
        $v.push($crate::Node::from($text));
        $crate::__mrk_markup_children!($v, $module, $($rest)*);
    }};
}

/// Builds an HTML [`Element`](crate::Element) tree with a declarative,
/// markup-like syntax. Available with the `html` feature.
///
/// Tag names resolve to the [`html`](mod@crate::html) module's factory
/// functions, so an unknown tag is a compile error. The braces may be
/// omitted for leaf/void elements (`img(src="x.png")`, `br()`).
/// Attribute keys may contain dashes (`data-value`, `aria-label`);
/// values must be string literals or interpolated expressions.
///
/// The macro evaluates to an [`Element`](crate::Element), so the result
/// composes with the rest of the API (`.render()`, `.append_attrs(...)`,
/// [`nodes!`](crate::nodes), ...).
///
/// # Interpolation
///
/// Rust values are spliced in with `{ expr }` groups. In *child*
/// position the expression must implement `Into<Node>`: `String` and
/// `&str` become **escaped** text nodes (use
/// [`Raw`](crate::html::Raw) for trusted, unescaped HTML), elements
/// and [`Node`](crate::Node)s are inserted as-is. In *attribute-value*
/// position the expression must implement `Into<AttributeValue>`
/// (`&'static str`, `String`, `Cow`).
///
/// ```
/// use mrk::*;
///
/// let title = String::from("Studio Shil");
/// let page = html! { html() {
///     head() { title() { {title} } }
///     body(class = {"dark"}) {
///         {el("p").set_children(nodes!["hi ", el("em").set_children(nodes!["there"])])}
///     }
/// } };
/// let out = page.render();
/// assert!(out.contains("<title>Studio Shil</title>"));
/// assert!(out.contains(r#"<body class="dark">"#));
/// assert!(out.contains("<p>hi <em>there</em></p>"));
/// ```
///
/// # Example
///
/// ```
/// use mrk::*;
///
/// let tree = html! { div(class="a b c" id="container") {
///     span(class="text") { "ok" }
///     div() { "sibling" }
///     div(data-value="true") { ul() { li() { "1" } li(class="second") { "2" } } }
/// } };
///
/// assert_eq!(
///     tree.render(),
///     r#"<div class="a b c" id="container"><span class="text">ok</span><div>sibling</div><div data-value="true"><ul><li>1</li><li class="second">2</li></ul></div></div>"#
/// );
/// ```
#[cfg(feature = "html")]
#[macro_export]
macro_rules! html {
    ($tag:ident ( $($attrs:tt)* ) { $($children:tt)* }) => {
        $crate::Element::from(
            $crate::__mrk_markup!($crate::html, $tag ( $($attrs)* ) { $($children)* }),
        )
    };
    ($tag:ident ( $($attrs:tt)* )) => {
        $crate::Element::from(
            $crate::__mrk_markup!($crate::html, $tag ( $($attrs)* )),
        )
    };
}

/// Builds an SVG [`Element`](crate::Element) tree with a declarative,
/// markup-like syntax. Available with the `svg` feature.
///
/// Tag names resolve to the [`svg`](mod@crate::svg) module's factory
/// functions (snake_case names such as `linear_gradient`, `font_face`),
/// so an unknown tag is a compile error. Attribute names are written
/// verbatim — camelCase idents like `viewBox` are valid as-is, and
/// dashed names like `stroke-width` are supported. Values must be
/// string literals or interpolated expressions. The braces may be
/// omitted for leaf elements.
///
/// The macro evaluates to an [`Element`](crate::Element).
///
/// # Interpolation
///
/// Same rules as [`html!`](macro@crate::html): `{ expr }` in child position
/// takes anything `Into<Node>` (`String`/`&str` become escaped text);
/// `{ expr }` in attribute-value position takes anything
/// `Into<AttributeValue>`.
///
/// ```
/// use mrk::*;
///
/// let w = String::from("10");
/// let icon = svg! { rect(width = {w} height="20") };
/// assert_eq!(icon.render(), r#"<rect width="10" height="20"></rect>"#);
/// ```
///
/// # Example
///
/// ```
/// use mrk::*;
///
/// let icon = svg! { svg(viewBox="0 0 10 10") {
///     circle(cx="5" cy="5" r="4")
///     line(x1="0" y1="0" x2="10" y2="10" stroke-width="1")
/// } };
///
/// assert_eq!(
///     icon.render(),
///     r#"<svg viewBox="0 0 10 10"><circle cx="5" cy="5" r="4"></circle><line x1="0" y1="0" x2="10" y2="10" stroke-width="1"></line></svg>"#
/// );
/// ```
#[cfg(feature = "svg")]
#[macro_export]
macro_rules! svg {
    ($tag:ident ( $($attrs:tt)* ) { $($children:tt)* }) => {
        $crate::Element::from(
            $crate::__mrk_markup!($crate::svg, $tag ( $($attrs)* ) { $($children)* }),
        )
    };
    ($tag:ident ( $($attrs:tt)* )) => {
        $crate::Element::from(
            $crate::__mrk_markup!($crate::svg, $tag ( $($attrs)* )),
        )
    };
}

#[cfg(test)]
mod tests;
