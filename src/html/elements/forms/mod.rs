//! Form elements (`<form>`, `<input>`, `<button>`, `<select>`, etc.).

mod form;
mod input;
mod output;
mod select;

pub use form::*;
pub use input::*;
pub use output::*;
pub use select::*;

#[cfg(test)]
mod tests;
