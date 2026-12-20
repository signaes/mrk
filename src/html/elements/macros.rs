//! HTML element wrapper macro and its HTML-specific globals tiers.
//!
//! Shared code-generation helpers live in [`crate::element_macros`].
//! The tier argument selects the generated attribute setters:
//!
//! - `all` — common globals, event handlers, and the full ARIA set
//! - `no_aria` — common globals and event handlers
//! - `aria_hidden_only` — common globals, event handlers, and `aria-hidden`

pub(crate) use crate::element_macros::{add_bool_methods, factory};

macro_rules! define_html_element {
    ($name:ident, $tag:literal, all) => {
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

    ($name:ident, $tag:literal, all, $($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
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

    ($name:ident, $tag:literal, no_aria) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };

    ($name:ident, $tag:literal, no_aria, $($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__attr_methods!($($method($attr, $doc)),+);
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };

    ($name:ident, $tag:literal, aria_hidden_only) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
            $crate::element_macros::__aria_hidden_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };

    ($name:ident, $tag:literal, aria_hidden_only, $($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
        $crate::element_macros::__define_struct!($name);
        impl $name {
            $crate::element_macros::__new_method!($tag);
            $crate::element_macros::__builder_methods!();
            $crate::element_macros::__attr_methods!($($method($attr, $doc)),+);
            $crate::element_macros::__common_globals_methods!();
            $crate::element_macros::__event_handlers_methods!();
            $crate::element_macros::__aria_hidden_methods!();
        }
        $crate::element_macros::__from_impls!($name);
    };
}

pub(crate) use define_html_element;

#[cfg(test)]
mod tests;
