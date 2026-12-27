// SPDX-License-Identifier: EUPL-1.2
//! The digest of a content.

use sha2::{Digest, Sha256};

/// The digest of a content, `sha256:` and its hexadecimal digits, `\r\n` read as `\n`: a checkout
/// that writes Windows line endings changes nothing.
pub fn digest(content: &[u8]) -> String {
    let text: Vec<u8> = content
        .iter()
        .enumerate()
        .filter(|&(at, &byte)| byte != b'\r' || content.get(at + 1) != Some(&b'\n'))
        .map(|(_, &byte)| byte)
        .collect();
    let hex: String = Sha256::digest(text).iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_endings_do_not_change_a_digest() {
        assert_eq!(digest(b"a = 1\r\nb = 2\r\n"), digest(b"a = 1\nb = 2\n"));
        assert_ne!(digest(b"a = 1\r\n"), digest(b"a = 2\n"));
        assert_ne!(digest(b"a\rb"), digest(b"ab"), "a carriage return alone is no line ending");
    }

    #[test]
    fn digests_are_sha256_in_hexadecimal() {
        // The example of FIPS 180-2, appendix B.1.
        assert_eq!(digest(b"abc"), "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
