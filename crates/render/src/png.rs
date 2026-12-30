//! An image written as a PNG, with nothing behind it.
//!
//! A PNG is a signature, a header, the pixels and an end. The pixels go through zlib, and the
//! stored form of a deflate stream is a length and the bytes — which is what this writes. The file
//! is larger than a compressed one and every reader on earth opens it.
//!
//! It is written by hand because the alternative is a dependency in a verification path that an
//! ordinary build must not carry. Nobody downloads anything to look at a component.

use crate::Image;

/// The bytes of a PNG holding this image.
#[must_use]
pub fn write(image: &Image) -> Vec<u8> {
    let mut out = Vec::with_capacity(image.pixels.len() + 1024);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);

    // What it is: how large, eight bits a channel, four channels, no interlacing.
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&image.width.to_be_bytes());
    header.extend_from_slice(&image.height.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);

    // Every row carries the filter it was written with in front of it. None of them are filtered,
    // because filtering buys size and this is not trying to be small.
    let mut raw = Vec::with_capacity(image.pixels.len() + image.height as usize);
    let stride = (image.width as usize) * 4;
    for row in 0..image.height as usize {
        raw.push(0);
        let from = row * stride;
        raw.extend_from_slice(&image.pixels[from..from + stride]);
    }
    chunk(&mut out, b"IDAT", &zlib(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// One chunk: its length, its name, its bytes and their check.
fn chunk(out: &mut Vec<u8>, name: &[u8; 4], body: &[u8]) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a chunk of an image this size is far under four thousand million bytes"
    )]
    let length = body.len() as u32;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(body);
    let mut checked = Vec::with_capacity(4 + body.len());
    checked.extend_from_slice(name);
    checked.extend_from_slice(body);
    out.extend_from_slice(&crc(&checked).to_be_bytes());
}

/// The most bytes one stored deflate block holds.
const MOST: usize = 65535;

/// A zlib stream holding these bytes, stored rather than compressed.
fn zlib(raw: &[u8]) -> Vec<u8> {
    // Deflate, a 32k window, no preset dictionary, and a check that makes the header a multiple of
    // thirty-one, which is what every reader looks for.
    let mut out = vec![0x78, 0x01];
    // The stored form: each block is a flag, a length, that length inverted, and the bytes.
    let mut at = 0usize;
    while at < raw.len() || raw.is_empty() {
        let take = (raw.len() - at).min(MOST);
        let last = u8::from(at + take >= raw.len());
        out.push(last);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a block is at most sixty-five thousand bytes, which is what the cast holds"
        )]
        let length = take as u16;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(&raw[at..at + take]);
        at += take;
        if raw.is_empty() {
            break;
        }
    }
    out.extend_from_slice(&adler(raw).to_be_bytes());
    out
}

/// The check a zlib stream ends with.
fn adler(bytes: &[u8]) -> u32 {
    let (mut low, mut high) = (1u32, 0u32);
    for byte in bytes {
        low = (low + u32::from(*byte)) % 65521;
        high = (high + low) % 65521;
    }
    (high << 16) | low
}

/// The check a PNG chunk ends with.
fn crc(bytes: &[u8]) -> u32 {
    let mut held = 0xffff_ffffu32;
    for byte in bytes {
        held ^= u32::from(*byte);
        for _ in 0..8 {
            held = if held & 1 == 1 {
                (held >> 1) ^ 0xedb8_8320
            } else {
                held >> 1
            };
        }
    }
    held ^ 0xffff_ffff
}
