/// Builds a `Vec<Node>` for use with `.set_children(...)`. Accepts `&'static str`,
/// `String`, and any element value (from `el(...)` or a factory).
///
/// # Example
///
/// ```
/// use mrk::*;
///
/// let tree = el("p").set_children(nodes!["Hello, ", "world"]);
/// assert_eq!(tree.children.len(), 2);
/// ```
#[macro_export]
macro_rules! nodes {
    () => {
        ::std::vec::Vec::<$crate::Node>::new()
    };
    ($($child:expr),+ $(,)?) => {
        ::std::vec![
            $(<_ as ::std::convert::Into<$crate::Node>>::into($child)),+
        ]
    };
}

#[cfg(test)]
mod tests;
