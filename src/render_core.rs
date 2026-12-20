//! Shared rendering impls for [`Element`], [`Node`], and [`Attribute`].
//!
//! These are always available (no feature gate). Void elements
//! (e.g. `<br>` self-closing) are always handled — the same list is
//! used regardless of which feature flags are active.

use crate::attributes::{Attribute, AttributeType};
use crate::constants::VOID_HTML_ELEMENTS;
use crate::element::Element;
use crate::node::Node;
use crate::renderable::Renderable;

enum Context {
    Void,
    VoidWithAttrs,
    WithoutAttrs,
    WithAttrs,
}

/// Per-character HTML escaping for attribute values and text nodes.
///
/// `with_capacity(s.len())` reserves the lower bound — the output can
/// only grow (each `&`, `<`, `>`, `"` becomes a 4–6 char entity). The
/// per-char `match` is intentional: it is branch-predictable, avoids a
/// lookup table for four cases, and keeps the common no-escape path a
/// single pass with no extra allocation.
pub(crate) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    s.chars().for_each(|c| match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(c),
    });
    out
}

impl Renderable for Element {
    fn render(&self) -> String {
        let attributes = self
            .attributes
            .iter()
            .map(|a| a.render())
            .collect::<Vec<_>>()
            .join(" ");
        let children = self
            .children
            .iter()
            .map(|c| c.render())
            .collect::<Vec<_>>()
            .join("");
        let has_attrs = !attributes.is_empty();
        let name = self.name.as_str();
        let is_void = VOID_HTML_ELEMENTS.contains(&name);
        let context = match (is_void, has_attrs) {
            (true, true) => Context::VoidWithAttrs,
            (true, false) => Context::Void,
            (false, true) => Context::WithAttrs,
            (false, false) => Context::WithoutAttrs,
        };
        match context {
            Context::Void => format!("<{}>", self.name),
            Context::VoidWithAttrs => format!("<{} {}>", self.name, attributes),
            Context::WithoutAttrs => {
                format!("<{}>{}</{}>", self.name, children, self.name)
            }
            Context::WithAttrs => {
                format!("<{} {}>{}</{}>", self.name, attributes, children, self.name)
            }
        }
    }
}

impl Renderable for Node {
    fn render(&self) -> String {
        match self {
            Node::Text(s) => escape(s.as_ref()),
            Node::Element(e) => e.render(),
            Node::Raw(s) => s.as_ref().to_string(),
        }
    }
}

impl Renderable for Attribute {
    fn render(&self) -> String {
        match &self.attr {
            AttributeType::KeyValue(v) => {
                format!("{}=\"{}\"", self.key, escape(v.as_str()))
            }
            AttributeType::Bool => self.key.to_string(),
        }
    }
}

#[cfg(test)]
mod tests;
