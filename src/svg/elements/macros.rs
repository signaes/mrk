//! SVG element wrapper macro.
//!
//! Shared code-generation helpers live in [`crate::element_macros`].
//! Every generated SVG wrapper uses the full globals/events/ARIA tier.

pub(crate) use crate::element_macros::factory;

macro_rules! define_svg_element {
    ($name:ident, $tag:literal) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
            $crate::element_macros::__aria_all_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };

    ($name:ident, $tag:literal, $($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__attr_methods!($($method($attr, $doc)),+);
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
            $crate::element_macros::__aria_all_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };
}

pub(crate) use define_svg_element;

#[cfg(test)]
mod tests;
