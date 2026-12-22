//! Percent-encoding for links and requests: no crate needed for one small
//! rule, and both the server and the client build URLs.

/// Writes `text` percent-encoded into `out`: every byte that is not a plain
/// letter, digit or one of `-._~` becomes `%XX`. Used for form bodies,
/// query strings and URL path segments.
pub fn percent_encode(text: &str, out: &mut String) {
    // Book ch. 8 (bytes of a string): `bytes()` walks the UTF-8 bytes, so a
    // character such as `é` becomes two `%XX` groups, as the format asks.
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unreserved_bytes_stay() {
        let mut out = String::new();
        percent_encode("aZ9-._~ &#+=:/?%\né", &mut out);
        assert_eq!(out, "aZ9-._~%20%26%23%2B%3D%3A%2F%3F%25%0A%C3%A9");
    }
}
