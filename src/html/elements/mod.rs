//! Typed HTML element wrappers.
//!
//! Each HTML tag has a corresponding typed wrapper struct (e.g.,
//! [`HtmlDiv`], [`HtmlAnchor`]). These wrap the generic [`Element`]
//! type and add element-specific attribute setter methods.
//!
//! Use the free factory functions ([`div`], [`a`], etc.) to construct
//! elements, then chain attribute setters and children.
//!
//! Each element definition declares its method identifiers and explicit
//! HTML attribute names side by side (for example `type_attr("type", ...)`,
//! `for_attr("for", ...)`, `http_equiv("http-equiv", ...)`,
//! `view_box("viewBox", ...)`). There is no implicit name conversion table;
//! The method identifier may carry an `_attr` suffix where needed to avoid a
//! Rust keyword or an existing method/global name (for example `type_attr`,
//! `for_attr`, `title_attr`).
//!
//! [`Element`]: crate::element::Element

mod document;
mod edit;
mod embedded;
mod foreign;
mod forms;
mod grouping;
mod interactive;
mod macros;
mod sections;
mod tables;
mod text;

pub use document::*;
pub use edit::*;
pub use embedded::*;
pub use foreign::*;
pub use forms::*;
pub use grouping::*;
pub use interactive::*;
pub use sections::*;
pub use tables::*;
pub use text::*;

#[cfg(test)]
mod tests;
