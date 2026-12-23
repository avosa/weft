//! The functions the page calls.
//!
//! The page never hands Rust a pointer. Instead Rust owns two buffers and tells the page where
//! they are: the page writes a request into the first and reads the answer out of the second.
//! That keeps every line on this side of the boundary safe, and the whole surface is four
//! functions, which is small enough to read in one sitting.

use std::cell::RefCell;

use crate::api::{Request, compile};

thread_local! {
    /// Where the page writes a request.
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Where the page reads an answer.
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Make room for a request of `length` bytes, and say where to write it.
///
/// The address stays valid until the next call to this function, which is the one place the
/// buffer can move.
#[unsafe(no_mangle)]
pub extern "C" fn weft_reserve(length: usize) -> usize {
    INPUT.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.resize(length, 0);
        buffer.as_ptr() as usize
    })
}

/// Compile the first `length` bytes of the request buffer, and say where the answer is.
#[unsafe(no_mangle)]
pub extern "C" fn weft_compile(length: usize) -> usize {
    let text = INPUT.with_borrow(|buffer| {
        let end = length.min(buffer.len());
        String::from_utf8_lossy(&buffer[..end]).into_owned()
    });
    // Nonsense in is a diagnostic out, never a panic: the page is a text box.
    let request: Request = serde_json::from_str(&text).unwrap_or_default();
    let answer = compile(&request);
    let json = serde_json::to_string(&answer).unwrap_or_default();
    OUTPUT.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.extend_from_slice(json.as_bytes());
        buffer.as_ptr() as usize
    })
}

/// How many bytes the last answer holds.
#[unsafe(no_mangle)]
pub extern "C" fn weft_answer_length() -> usize {
    OUTPUT.with_borrow(Vec::len)
}

/// The Weft release this module is, written into the answer buffer.
#[unsafe(no_mangle)]
pub extern "C" fn weft_version() -> usize {
    OUTPUT.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.extend_from_slice(crate::api::WEFT_VERSION.as_bytes());
        buffer.as_ptr() as usize
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write a request the way the page does, and read the answer back.
    fn round_trip(request: &str) -> String {
        let bytes = request.as_bytes();
        weft_reserve(bytes.len());
        INPUT.with_borrow_mut(|buffer| buffer.copy_from_slice(bytes));
        weft_compile(bytes.len());
        let length = weft_answer_length();
        OUTPUT.with_borrow(|buffer| String::from_utf8_lossy(&buffer[..length]).into_owned())
    }

    #[test]
    fn reserving_says_where_to_write_and_makes_room() {
        let address = weft_reserve(64);
        assert_ne!(address, 0);
        INPUT.with_borrow(|buffer| assert_eq!(buffer.len(), 64));
    }

    #[test]
    fn reserving_nothing_is_allowed() {
        weft_reserve(0);
        INPUT.with_borrow(|buffer| assert_eq!(buffer.len(), 0));
        assert_eq!(
            weft_compile(0),
            OUTPUT.with_borrow(|buffer| buffer.as_ptr() as usize)
        );
    }

    #[test]
    fn a_request_comes_back_as_an_answer() {
        let answer = round_trip(
            &serde_json::json!({
                "name": "Card.ui.vue",
                "source": "<script setup lang=\"ts\"></script>\n<template><Text>hi</Text></template>",
            })
            .to_string(),
        );
        assert!(answer.contains("\"outputs\""), "{answer}");
        assert!(answer.contains("\"ios\""), "{answer}");
        assert!(answer.contains("\"android\""), "{answer}");
        assert!(answer.contains("\"web\""), "{answer}");
    }

    #[test]
    fn nonsense_in_comes_back_as_a_diagnostic_rather_than_a_crash() {
        let answer = round_trip("not json at all");
        assert!(answer.contains("\"failed\":true"), "{answer}");
    }

    #[test]
    fn a_length_longer_than_the_buffer_is_clamped() {
        weft_reserve(4);
        weft_compile(4096);
        assert!(weft_answer_length() > 0);
    }

    #[test]
    fn the_version_lands_in_the_answer_buffer() {
        weft_version();
        let length = weft_answer_length();
        let text =
            OUTPUT.with_borrow(|buffer| String::from_utf8_lossy(&buffer[..length]).into_owned());
        assert_eq!(text, crate::api::WEFT_VERSION);
    }
}
