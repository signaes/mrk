//! Semantic string wrappers for markup names and attribute values.

use std::borrow::Cow;
use std::fmt;

macro_rules! string_newtype {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(Cow<'static, str>);

        impl $name {
            /// Construct a value from a string-like input.
            pub fn new(value: impl Into<Cow<'static, str>>) -> Self {
                Self(value.into())
            }

            /// Borrow the wrapped string.
            pub fn as_str(&self) -> &str {
                self.0.as_ref()
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl From<&'static str> for $name {
            fn from(value: &'static str) -> Self {
                Self(Cow::Borrowed(value))
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(Cow::Owned(value))
            }
        }

        impl From<Cow<'static, str>> for $name {
            fn from(value: Cow<'static, str>) -> Self {
                Self(value)
            }
        }

        impl PartialEq<str> for $name {
            fn eq(&self, other: &str) -> bool {
                self.as_str() == other
            }
        }

        impl<'a> PartialEq<&'a str> for $name {
            fn eq(&self, other: &&'a str) -> bool {
                self.as_str() == *other
            }
        }
    };
}

string_newtype!(
    /// The name of a markup tag, such as `div` or `clipPath`.
    TagName
);

string_newtype!(
    /// The name of a markup attribute, such as `class` or `aria-label`.
    AttributeName
);

string_newtype!(
    /// The value of a `key="value"` attribute.
    AttributeValue
);

#[cfg(test)]
mod tests;
