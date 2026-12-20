//! Embedded content elements (`<img>`, `<video>`, `<audio>`, etc.).

mod frame;
mod image;
mod map;
mod media;

pub use frame::*;
pub use image::*;
pub use map::*;
pub use media::*;

#[cfg(test)]
mod tests;
