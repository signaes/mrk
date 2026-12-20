//! The core in-memory element: tag name + attributes + children.
//!
//! Use [`el`] (or [`Element::new`]) to construct, then chain
//! `.append_attrs(...)` and `.set_children(...)`. For pure-HTML trees, the
//! `html` feature adds 114 tag-specific factories (e.g. `div()`, `p()`).
//!
//! ```
//! use mrk::*;
//!
//! let link = el("a")
//!     .append_attrs(vec![attr("href").value("/home")])
//!     .set_children(nodes!["Home"]);
//! ```

use crate::attributes::Attribute;
use crate::names::TagName;
use crate::node::Node;

/// A markup element: name, attributes, children.
///
/// Plain struct with three fields so it composes cleanly with
/// [`Node::Element`](crate::Node::Element). The conventional
/// builders live on [`Element`] itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Tag name (e.g. `"div"`, `"custom-tag"`).
    pub name: TagName,
    /// Attributes in source order.
    pub attributes: Vec<Attribute>,
    /// Child nodes (text, raw HTML, or nested elements).
    pub children: Vec<Node>,
}

impl Element {
    /// Construct an empty element with `name` and no attributes or
    /// children.
    pub fn new(name: impl Into<TagName>) -> Self {
        Element {
            name: name.into(),
            attributes: vec![],
            children: vec![],
        }
    }

    /// Append attributes to the element.
    ///
    /// Attributes accumulate: calling `append_attrs` twice keeps both
    /// batches. To discard existing attributes instead, use
    /// [`set_attrs`](Element::set_attrs).
    ///
    /// # Example
    ///
    /// ```
    /// use mrk::*;
    ///
    /// let e = el("a").append_attrs(vec![attr("href").value("/")]);
    /// assert_eq!(e.attributes.len(), 1);
    /// ```
    pub fn append_attrs(mut self, attributes: Vec<Attribute>) -> Self {
        self.attributes.extend(attributes);
        self
    }

    /// Set the element's attributes, replacing any previously set.
    ///
    /// Counterpart to [`append_attrs`](Element::append_attrs), which
    /// accumulates instead.
    ///
    /// # Example
    ///
    /// ```
    /// use mrk::*;
    ///
    /// let e = el("a")
    ///     .append_attrs(vec![attr("href").value("/")])
    ///     .set_attrs(vec![attr("class").value("link")]);
    /// assert_eq!(e.attributes.len(), 1);
    /// assert_eq!(e.attributes[0].key, "class");
    /// ```
    pub fn set_attrs(mut self, attributes: Vec<Attribute>) -> Self {
        self.attributes = attributes;
        self
    }

    /// Append a single attribute to the element.
    pub fn push_attr(mut self, attr: Attribute) -> Self {
        self.attributes.push(attr);
        self
    }

    /// Set the element's children, replacing any previously set.
    ///
    /// Note the asymmetry with [`append_attrs`](Element::append_attrs):
    /// children *replace*, attributes *append* — the `set_` / `append_`
    /// prefixes mark which is which.
    ///
    /// Use the `nodes!` macro to build the children list with mixed
    /// strings and elements:
    ///
    /// # Example
    ///
    /// ```
    /// use mrk::*;
    ///
    /// let e = el("p").set_children(nodes!["hi"]);
    /// assert_eq!(e.children.len(), 1);
    /// ```
    ///
    /// Children set on an HTML void element (such as `br` or `img`) are
    /// stored but ignored when rendering, because void elements have no
    /// closing tag or content.
    ///
    /// A plain `vec![]` works just as well — `set_children` takes any
    /// `Vec<Node>`; `nodes!` is only shorthand for the conversions:
    ///
    /// ```
    /// use mrk::*;
    ///
    /// let e = el("p").set_children(vec![Node::from("hi"), Node::from(el("b"))]);
    /// assert_eq!(e.children.len(), 2);
    /// ```
    pub fn set_children(mut self, children: Vec<Node>) -> Self {
        self.children = children;
        self
    }
}

/// Construct an empty element with `name`. Convenience wrapper for
/// [`Element::new`].
pub fn el(name: impl Into<TagName>) -> Element {
    Element::new(name)
}

#[cfg(test)]
mod tests;
