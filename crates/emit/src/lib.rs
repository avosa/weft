//! What every emitter shares.
//!
//! The writer, the header a generated file carries, and the name casing each language expects.
//! Three emitters reading alike is what stops a fourth from inventing its own spelling of the
//! same thing.

mod tokens;
mod writer;

pub use tokens::{
    TokenNames, color_contrast, color_pair, dimension_at, typography_at, varies_by_width,
    varying_tokens,
};
pub use writer::{
    Writer, camel_from_kebab, header, kotlin_safe, lower_camel, number, quoted, upper_camel,
};
