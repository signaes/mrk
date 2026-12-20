//! Typed SVG element wrappers.
//!
//! Each SVG tag has a corresponding typed wrapper struct (e.g.
//! [`SvgCircle`], [`SvgRect`]). These wrap the generic [`Element`] type
//! and add element-specific attribute setter methods.
//!
//! Use the free factory functions ([`circle`], [`rect`], etc.) to
//! construct elements, then chain attribute setters and children.
//!
//! Each element definition declares its method identifiers and explicit
//! SVG attribute names side by side (for example `view_box("viewBox", ...)`,
//! `preserve_aspect_ratio("preserveAspectRatio", ...)`,
//! `stroke_width("stroke-width", ...)`). There is no implicit name
//! conversion table; `_attr` is only a suffix used when the method name
//! would collide with a Rust keyword or another method.
//!
//! Every wrapper is generated with the full ARIA set plus all common
//! globals and event handlers, per SVG 2.
//!
//! [`Element`]: crate::element::Element

mod animation;
mod container;
mod descriptive;
mod filter;
mod font;
mod gradient;
mod macros;
mod mask;
mod pattern_;
mod shapes;
mod text;

pub use animation::*;
pub use container::*;
pub use descriptive::*;
pub use filter::*;
pub use font::*;
pub use gradient::*;
pub use mask::*;
pub use pattern_::*;
pub use shapes::*;
pub use text::*;

#[cfg(test)]
mod tests;
