/// Types that can be rendered to an HTML string.
///
/// Implement this trait to make your own types renderable via [`render`].
///
/// # Why no `Display` impl
///
/// `Renderable` is deliberately not implemented through
/// [`fmt::Display`](std::fmt::Display), and the data types do not
/// implement `Display` either. Use [`render()`] (or `.render()`) when
/// you want HTML, and `format!("{:?}", el)` for the struct repr.
/// For the `.mrk` wire format, see the
/// [`mrk-ir`](https://crates.io/crates/mrk-ir) crate.
///
/// # Example
///
/// ```
/// use mrk::*;
///
/// struct Page(&'static str);
///
/// impl Renderable for Page {
///     fn render(&self) -> String {
///         format!("<title>{}</title>", self.0)
///     }
/// }
///
/// assert_eq!(render(Page("Home")), "<title>Home</title>");
/// ```
pub trait Renderable {
    /// Returns the HTML representation of this value.
    fn render(&self) -> String;
}

/// References render through to the underlying value, so `&sheet`
/// can be passed anywhere a [`Renderable`] is expected.
impl<T: Renderable + ?Sized> Renderable for &T {
    fn render(&self) -> String {
        (**self).render()
    }
}

/// Boxes render through to the underlying value, so
/// `Box<dyn Renderable>` can be passed anywhere a [`Renderable`] is
/// expected (useful for heterogeneous collections).
impl<T: Renderable + ?Sized> Renderable for Box<T> {
    fn render(&self) -> String {
        (**self).render()
    }
}

/// Renders any [`Renderable`] type to its HTML string.
pub fn render(t: impl Renderable) -> String {
    t.render()
}

#[cfg(test)]
mod tests;
