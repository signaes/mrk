//! HTML-style attributes: `key=value` pairs and bare `key` (boolean)
//! presence attributes.
//!
//! An [`Attribute`] is the unit you put on an
//! [`Element`](crate::Element). Use [`attr`] to start a builder and
//! either `.value(...)` (for `key=value`) or leave it bare (for `key`):
//!
//! ```
//! use mrk::*;
//!
//! let el = el("a")
//!     .append_attrs(vec![attr("href").value("/")])
//!     .set_children(nodes!["home"]);
//! ```

use crate::names::{AttributeName, AttributeValue};

/// The two attribute flavors an HTML element can carry.
///
/// See the [`attr`] builder for the conventional way to construct one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeType {
    /// `key="value"` — the attribute carries a string value.
    ///
    /// The key lives in [`Attribute::key`]; this variant stores only the value.
    KeyValue(AttributeValue),
    /// Boolean attribute — present without a value (e.g. `disabled`,
    /// `checked`, `readonly`).
    ///
    /// Carries no data: the key lives in [`Attribute::key`]. Renders
    /// as just the key.
    Bool,
}

/// A single attribute on an element: name + flavor.
///
/// Built with [`attr`]:
///
/// ```
/// use mrk::*;
/// let a = attr("href").value("/");
/// assert_eq!(a.key, "href");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    /// The attribute name.
    pub key: AttributeName,
    /// The attribute's value or boolean-flag flavor.
    pub attr: AttributeType,
}

impl Attribute {
    /// Construct an `Attribute` in [`AttributeType::Bool`] flavor from `key`.
    ///
    /// For a `key=value` pair, call `.value(v)` on the result.
    pub fn new(key: impl Into<AttributeName>) -> Self {
        Attribute {
            key: key.into(),
            attr: AttributeType::Bool,
        }
    }

    /// Convert this attribute into a `key=value` pair, replacing any
    /// previous flavor.
    ///
    /// ```
    /// use mrk::*;
    /// let a = attr("class").value("container");
    /// ```
    pub fn value(mut self, v: impl Into<AttributeValue>) -> Self {
        self.attr = AttributeType::KeyValue(v.into());
        self
    }
}

/// Begin building an attribute.
///
/// Returns a boolean-flavored attribute by default; chain `.value(v)`
/// to make it `key="value"`. The key accepts anything convertible
/// into [`AttributeName`] — a literal, a `String`, or a `Cow` —
/// matching [`Element::new`](crate::Element::new).
pub fn attr(k: impl Into<AttributeName>) -> Attribute {
    Attribute::new(k)
}

#[cfg(test)]
mod tests;
