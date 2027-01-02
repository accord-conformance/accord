//! The web request that a test describes for the CGI program (lines 2524-2643), and its answer.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use accord_phpt::{Test, trim};
use regex::bytes::Regex;

use crate::test_run::{Env, set};

/// Names and values, in the order of the text.
type Headers = Vec<(Vec<u8>, Vec<u8>)>;

const FORM: &str = "application/x-www-form-urlencoded";

/// Sets the variables of the request and returns its body, if it has one. `env` holds what the
/// test's ENV section set.
pub fn prepare(test: &Test, env: &mut Env) -> Result<Option<Vec<u8>>, String> {
    let is_set = |env: &Env, name: &str| {
        env.get(OsStr::new(name)).is_some_and(|value| !matches!(value.as_bytes(), b"" | b"0"))
    };
    if !is_set(env, "QUERY_STRING") {
        set(env, "QUERY_STRING", OsStr::from_bytes(trim(test.get("GET").unwrap_or_default())));
    }
    set(env, "HTTP_COOKIE", OsStr::from_bytes(trim(test.get("COOKIE").unwrap_or_default())));

    let raw = [("POST_RAW", "POST"), ("PUT", "PUT")]
        .into_iter()
        .find_map(|(section, method)| Some((test.non_empty(section)?, method)));
    let body = if let Some((text, method)) = raw {
        let body = raw_body(trim(text), env);
        if matches!(body.as_slice(), b"" | b"0") {
            return Err("empty request".to_owned());
        }
        if method == "PUT" || !is_set(env, "REQUEST_METHOD") {
            set(env, "REQUEST_METHOD", method);
        }
        set(env, "CONTENT_LENGTH", body.len().to_string());
        body
    } else if let Some(text) = test.non_empty("POST") {
        let body = trim(text).to_vec();
        set(env, "REQUEST_METHOD", "POST");
        if !is_set(env, "CONTENT_TYPE") {
            set(env, "CONTENT_TYPE", FORM);
        }
        if !is_set(env, "CONTENT_LENGTH") {
            set(env, "CONTENT_LENGTH", body.len().to_string());
        }
        body
    } else if let Some((text, encoding)) = [("GZIP_POST", "gzip"), ("DEFLATE_POST", "deflate")]
        .into_iter()
        .find_map(|(section, encoding)| Some((test.non_empty(section)?, encoding)))
    {
        let body = if encoding == "gzip" { gzip(trim(text)) } else { zlib(trim(text)) };
        set(env, "HTTP_CONTENT_ENCODING", encoding);
        set(env, "REQUEST_METHOD", "POST");
        set(env, "CONTENT_TYPE", FORM);
        set(env, "CONTENT_LENGTH", body.len().to_string());
        body
    } else {
        set(env, "REQUEST_METHOD", "GET");
        env.remove(OsStr::new("CONTENT_TYPE"));
        env.remove(OsStr::new("CONTENT_LENGTH"));
        return Ok(None);
    };
    Ok(Some(body))
}

/// Takes the first `Content-Type` line out of the body, unless ENV already set the type.
fn raw_body(text: &[u8], env: &mut Env) -> Vec<u8> {
    let content_type = Regex::new(r"(?i-u)^Content-Type:(.*)").expect("valid pattern");
    let mut lines = Vec::new();
    for line in text.split(|b| *b == b'\n') {
        let known = env.get(OsStr::new("CONTENT_TYPE")).is_some_and(|value| !value.is_empty());
        match content_type.captures(line).filter(|_| !known) {
            Some(found) => {
                let value: Vec<u8> = found[1].iter().copied().filter(|b| *b != b'\r').collect();
                set(env, "CONTENT_TYPE", OsStr::from_bytes(trim(&value)));
            }
            None => lines.push(line),
        }
    }
    lines.join(&b'\n')
}

/// Splits the answer into its headers and its body (lines 2812-2825). Without an empty line there
/// are no headers.
pub fn split_response(output: &[u8]) -> (Headers, &[u8]) {
    let pattern = Regex::new(r"(?s-u)^(.*?)\r?\n\r?\n(.*)").expect("valid pattern");
    let Some(parts) = pattern.captures(output) else { return (Vec::new(), output) };
    (headers(&parts[1]), parts.get(2).expect("always there").as_bytes())
}

/// Compares the headers with EXPECTHEADERS (lines 2831-2861). The two texts are the expected headers
/// and those of the answer with the same names.
pub fn check_headers(expected: &[u8], actual: &[(Vec<u8>, Vec<u8>)]) -> (bool, Vec<u8>, Vec<u8>) {
    let (mut passed, mut wanted, mut found) = (true, Vec::new(), Vec::new());
    let expected = headers(expected);
    for (i, (name, value)) in expected.iter().enumerate() {
        // A later header replaces an earlier one with the same name, in both lists.
        if expected[i + 1..].iter().any(|(later, _)| later == name) {
            continue;
        }
        let answer = actual.iter().rev().find(|(n, _)| n == name).map(|(_, value)| value);
        passed &= answer == Some(value);
        wanted.push([name.as_slice(), b": ", value, b"\n"].concat());
        found.extend(answer.map(|value| [name.as_slice(), b": ", value, b"\n"].concat()));
    }
    (passed, wanted.concat(), found.concat())
}

fn headers(text: &[u8]) -> Headers {
    text.split(|b| b"\r\n".contains(b))
        .filter_map(|line| {
            let at = line.iter().position(|b| *b == b':')?;
            Some((trim(&line[..at]).to_vec(), trim(&line[at + 1..]).to_vec()))
        })
        .collect()
}

/// A gzip file that is not made smaller, which every reader accepts. Accord has no compression library.
fn gzip(data: &[u8]) -> Vec<u8> {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    let length = u32::try_from(data.len()).expect("requests are small");
    let header = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3];
    [&header, stored(data).as_slice(), &(!crc).to_le_bytes(), &length.to_le_bytes()].concat()
}

/// The same in the zlib format, which HTTP calls "deflate".
fn zlib(data: &[u8]) -> Vec<u8> {
    let (a, b) = data.iter().fold((1u32, 0u32), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    [&[0x78, 0x01], stored(data).as_slice(), &(b << 16 | a).to_be_bytes()].concat()
}

/// Uncompressed deflate blocks (RFC 1951, 3.2.4).
fn stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chunks = data.chunks(usize::from(u16::MAX)).peekable();
    while let Some(chunk) = chunks.next() {
        let length = u16::try_from(chunk.len()).expect("chunks are small");
        out.push(u8::from(chunks.peek().is_none()));
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    fn request(sections: &str, env: &[(&str, &str)]) -> (Env, Option<Vec<u8>>) {
        let text = format!("--TEST--\n--FILE--\n--EXPECT--\n{sections}");
        let test = Test::parse(text.as_bytes(), |_| None).unwrap();
        let mut env = env.iter().map(|(n, v)| (OsString::from(n), OsString::from(v))).collect();
        let body = prepare(&test, &mut env).unwrap();
        (env, body)
    }

    fn get<'a>(env: &'a Env, name: &str) -> Option<&'a str> {
        env.get(OsStr::new(name))?.to_str()
    }

    #[test]
    fn a_query_has_no_body() {
        let (env, body) = request("--GET--\na=1&b=2\n--COOKIE--\nc=3\n", &[]);
        assert_eq!(body, None);
        assert_eq!(get(&env, "QUERY_STRING"), Some("a=1&b=2"));
        assert_eq!(get(&env, "HTTP_COOKIE"), Some("c=3"));
        assert_eq!((get(&env, "REQUEST_METHOD"), get(&env, "CONTENT_LENGTH")), (Some("GET"), None));
        let (env, _) = request("--GET--\na=1\n", &[("QUERY_STRING", "x")]);
        assert_eq!(get(&env, "QUERY_STRING"), Some("x"));
    }

    #[test]
    fn a_form_is_posted() {
        let (env, body) = request("--POST--\na=1\n", &[]);
        assert_eq!(body.unwrap(), b"a=1");
        assert_eq!(
            (get(&env, "CONTENT_TYPE"), get(&env, "CONTENT_LENGTH")),
            (Some(FORM), Some("3"))
        );
        assert_eq!(get(&env, "REQUEST_METHOD"), Some("POST"));
    }

    #[test]
    fn a_raw_body_names_its_type() {
        let text = "Content-Type: text/plain\r\na\nContent-Type: b\n";
        let (env, body) = request(&format!("--POST_RAW--\n{text}"), &[("REQUEST_METHOD", "PATCH")]);
        assert_eq!(body.unwrap(), b"a\nContent-Type: b");
        assert_eq!(get(&env, "CONTENT_TYPE"), Some("text/plain"));
        assert_eq!(get(&env, "REQUEST_METHOD"), Some("PATCH"));
        let (env, body) = request("--PUT--\nab\n", &[("REQUEST_METHOD", "PATCH")]);
        assert_eq!(body.unwrap(), b"ab");
        assert_eq!((get(&env, "REQUEST_METHOD"), get(&env, "CONTENT_TYPE")), (Some("PUT"), None));
    }

    #[test]
    fn encoded_bodies() {
        // Checked with `gzip -d` and Python's zlib.
        let (env, body) = request("--GZIP_POST--\nabc\n", &[]);
        let expected =
            b"\x1f\x8b\x08\0\0\0\0\0\0\x03\x01\x03\0\xfc\xffabc\xc2\x41\x24\x35\x03\0\0\0";
        assert_eq!(body.unwrap(), expected);
        assert_eq!(get(&env, "HTTP_CONTENT_ENCODING"), Some("gzip"));
        let (_, body) = request("--DEFLATE_POST--\nabc\n", &[]);
        assert_eq!(body.unwrap(), b"\x78\x01\x01\x03\0\xfc\xffabc\x02\x4d\x01\x27");
    }

    #[test]
    fn responses() {
        let (headers, body) = split_response(b"A: 1\r\nB: x:y\r\nA: 2\r\n\r\nbody\n\nmore");
        assert_eq!(body, b"body\n\nmore");
        assert!(check_headers(b"A: 2\nB: x:y\n", &headers).0);
        assert!(check_headers(b"A: 1\nA: 2\n", &headers).0);
        let (passed, wanted, found) = check_headers(b"A: 1\nC: 3\n", &headers);
        assert!(!passed);
        assert_eq!((wanted.as_slice(), found.as_slice()), (&b"A: 1\nC: 3\n"[..], &b"A: 2\n"[..]));
        assert_eq!(split_response(b"no headers\n"), (vec![], &b"no headers\n"[..]));
    }
}
