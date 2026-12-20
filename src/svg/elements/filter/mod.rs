//! Filter primitives (`feBlend`, `feColorMatrix`, etc.) and top-level
//! `<filter>` container.

mod blend;
mod container;
mod effect;
mod lighting;
mod transfer;

pub use blend::*;
pub use container::*;
pub use effect::*;
pub use lighting::*;
pub use transfer::*;

#[cfg(test)]
mod tests;
