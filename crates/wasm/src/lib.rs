#![allow(
    unsafe_code,
    reason = "exporting a symbol across the WebAssembly ABI needs no_mangle, which the lint \
              covers; no unsafe block appears in this crate, and tools/unsafe-check.sh proves it"
)]

//! The compiler as `WebAssembly`.
//!
//! Four functions: reserve, compile, read the length, read the answer. Rust owns both buffers and
//! tells the page where they are, so nothing on this side of the boundary is unsafe, and the
//! playground cannot drift away from the compiler it demonstrates.

mod api;
mod exports;

pub use api::{Answer, Request, compile};
pub use exports::{weft_answer_length, weft_compile, weft_reserve, weft_version};
