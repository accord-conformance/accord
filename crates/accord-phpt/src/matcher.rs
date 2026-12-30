use regex::bytes::{Regex, RegexBuilder};

use crate::trim;

/// The output a test expects.
#[derive(Clone, Debug)]
pub struct Expectation {
    text: Vec<u8>,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Exact,
    Format,
    Regex,
}

/// Lines 2810 and 2867-2885: trimmed, and with `\r\n` as `\n`.
pub fn normalize(output: &[u8]) -> Vec<u8> {
    crlf_to_lf(trim(output))
}

fn crlf_to_lf(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for (i, byte) in text.iter().enumerate() {
        if *byte != b'\r' || text.get(i + 1) != Some(&b'\n') {
            out.push(*byte);
        }
    }
    out
}

impl Expectation {
    pub fn exact(text: &[u8]) -> Self {
        Self { text: normalize(text), kind: Kind::Exact }
    }

    pub fn format(text: &[u8]) -> Self {
        Self { text: normalize(text), kind: Kind::Format }
    }

    pub fn regex(text: &[u8]) -> Self {
        Self { text: normalize(text), kind: Kind::Regex }
    }

    /// The normalized expected text, for diffs.
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// Whether normalized output matches (lines 2866-2894). The error says why a
    /// pattern cannot be used.
    pub fn matches(&self, output: &[u8]) -> Result<bool, String> {
        match self.kind {
            Kind::Exact => Ok(output == self.text),
            Kind::Format => Ok(compile(&format_to_regex(&self.text))?.is_match(output)),
            Kind::Regex => match without(&self.text) {
                Some((pattern, forbidden)) => {
                    let found = compile(&to_rust_regex(&pattern))?.captures(output);
                    let rest = found.as_ref().and_then(|found| found.name("rest"));
                    Ok(rest.is_some_and(|rest| !contains(rest.as_bytes(), &forbidden)))
                }
                None => Ok(compile(&to_rust_regex(&self.text))?.is_match(output)),
            },
        }
    }

    /// Replaces the output lines at the start and end that match their expected line
    /// with that line, so that a diff shows only real differences (lines 3218-3232).
    pub fn align(&self, output: &[u8]) -> Vec<u8> {
        if self.kind == Kind::Exact {
            return output.to_vec();
        }
        let expected: Vec<&[u8]> = self.text.split(|b| *b == b'\n').collect();
        let mut lines: Vec<&[u8]> = output.split(|b| *b == b'\n').collect();
        let matches = |expected: &[u8], line: &[u8]| {
            expected == line
                || Self { text: expected.to_vec(), kind: self.kind }.matches(line).unwrap_or(false)
        };
        let common = expected.len().min(lines.len());
        let start = (0..common).take_while(|i| matches(expected[*i], lines[*i])).count();
        lines[..start].copy_from_slice(&expected[..start]);
        for i in 1..=common - start {
            let (e, l) = (expected.len() - i, lines.len() - i);
            if !matches(expected[e], lines[l]) {
                break;
            }
            lines[l] = expected[e];
        }
        lines.join(&b'\n')
    }
}

/// `/^…$/s`, on bytes. As in PHP, a top-level `|` in EXPECTREGEX is not grouped.
fn compile(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(&format!("^{pattern}$"))
        .unicode(false)
        .dot_matches_new_line(true)
        .size_limit(256 << 20)
        .build()
        .map_err(|e| format!("cannot use the expected pattern: {e}"))
}

/// `expectf_to_regex`, lines 3146-3194.
fn format_to_regex(text: &[u8]) -> String {
    let mut pattern = String::new();
    let mut rest = text;
    while let Some(start) = find(rest, b"%r") {
        // A start tag without an end tag is ordinary text.
        let Some(length) = find(&rest[start + 2..], b"%r") else { break };
        quote(&rest[..start], &mut pattern);
        pattern.push('(');
        pattern.push_str(&to_rust_regex(&rest[start + 2..start + 2 + length]));
        pattern.push(')');
        rest = &rest[start + 4 + length..];
    }
    quote(rest, &mut pattern);

    let mut out = String::with_capacity(pattern.len() * 2);
    let mut rest = pattern.as_str();
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let placeholder = rest[at + 1..].chars().next().and_then(placeholder);
        out.push_str(placeholder.unwrap_or("%"));
        rest = &rest[at + 1 + usize::from(placeholder.is_some())..];
    }
    out + rest
}

fn placeholder(letter: char) -> Option<&'static str> {
    Some(match letter {
        'e' => "/",
        's' => r"[^\r\n]+",
        'S' => r"[^\r\n]*",
        'a' => ".+?",
        'A' => ".*?",
        'w' => r"\s*",
        'i' => r"[+-]?\d+",
        'd' => r"\d+",
        'x' => "[0-9a-fA-F]+",
        // PHP writes this with a lookahead, which the regex crate does not have. Same language.
        'f' => r"[+-]?(?:\d+(?:\.\d+)?|\.\d+)(?:[Ee][+-]?\d+)?",
        'c' => ".",
        '0' => r"\x00",
        _ => return None,
    })
}

fn find(text: &[u8], needle: &[u8]) -> Option<usize> {
    text.windows(needle.len()).position(|w| w == needle)
}

fn quote(text: &[u8], out: &mut String) {
    for byte in text {
        push_byte(*byte, out, |c, out| out.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))));
    }
}

fn push_byte(byte: u8, out: &mut String, ascii: impl Fn(char, &mut String)) {
    if byte.is_ascii() {
        ascii(byte as char, out);
    } else {
        out.push_str(&format!("\\x{byte:02X}"));
    }
}

/// The regex crate has no lookaround. The one use of it in php-src is `((?!text).)*$`: anything to the
/// end that does not contain the text. This returns the pattern without that condition, and the text.
fn without(pattern: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let condition = Regex::new(r"(?-u)^(.*)\(\(\?!([\w ]+)\)\.\)\*\$?$").expect("valid pattern");
    let found = condition.captures(pattern)?;
    Some(([&found[1], b"(?<rest>.*)"].concat(), found[2].to_vec()))
}

fn contains(text: &[u8], part: &[u8]) -> bool {
    text.windows(part.len()).any(|window| window == part)
}

/// Rewrites what PCRE accepts and the regex crate reads differently: a literal `{`,
/// octal escapes such as `\0`, `\<` and `\>`, and `[`, `&&`, `--` and `~~` in a class.
fn to_rust_regex(pattern: &[u8]) -> String {
    let mut out = String::new();
    let mut in_class = false;
    let mut i = 0;
    while i < pattern.len() {
        let byte = pattern[i];
        let next = pattern.get(i + 1).copied();
        match byte {
            b'\\' => {
                i += 1;
                match next {
                    Some(b'0') => {
                        let digits = pattern[i..]
                            .iter()
                            .take(3)
                            .take_while(|b| (b'0'..=b'7').contains(b))
                            .count();
                        let value = pattern[i..i + digits]
                            .iter()
                            .fold(0u32, |v, b| v * 8 + u32::from(b - b'0'));
                        out.push_str(&format!("\\x{value:02X}"));
                        i += digits - 1;
                    }
                    Some(c @ (b'<' | b'>')) => out.push(c as char),
                    Some(c) if c.is_ascii() => {
                        out.push('\\');
                        out.push(c as char);
                    }
                    Some(c) => push_byte(c, &mut out, |_, _| {}),
                    None => out.push('\\'),
                }
            }
            b'[' if in_class && next != Some(b':') => out.push_str("\\["),
            b'[' if !in_class => {
                in_class = true;
                out.push('[');
                if next == Some(b'^') {
                    out.push('^');
                    i += 1;
                }
                if pattern.get(i + 1) == Some(&b']') {
                    out.push_str("\\]");
                    i += 1;
                }
            }
            b'[' => {
                // A POSIX class such as [:alpha:].
                let end = find(&pattern[i..], b":]").map_or(pattern.len(), |e| i + e + 2);
                out.push_str(&String::from_utf8_lossy(&pattern[i..end]));
                i = end - 1;
            }
            b']' => {
                in_class = false;
                out.push(']');
            }
            b'&' | b'~' if in_class => {
                out.push('\\');
                out.push(byte as char);
            }
            b'-' if in_class && next == Some(b'-') => out.push_str("\\-"),
            b'{' if !in_class && !is_quantifier(&pattern[i + 1..]) => out.push_str("\\{"),
            _ => push_byte(byte, &mut out, |c, out| out.push(c)),
        }
        i += 1;
    }
    out
}

/// Whether the text after `{` completes `{n}`, `{n,}` or `{n,m}`.
fn is_quantifier(rest: &[u8]) -> bool {
    let Some(end) = rest.iter().position(|b| *b == b'}') else { return false };
    let mut parts = rest[..end].splitn(2, |b| *b == b',');
    let digits = |part: &[u8]| part.iter().all(u8::is_ascii_digit);
    parts.next().is_some_and(|min| !min.is_empty() && digits(min))
        && parts.next().is_none_or(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(expected: &str, output: &str) -> bool {
        Expectation::format(expected.as_bytes()).matches(&normalize(output.as_bytes())).unwrap()
    }

    fn regex(expected: &str, output: &[u8]) -> bool {
        Expectation::regex(expected.as_bytes()).matches(output).unwrap()
    }

    #[test]
    fn exact_ignores_line_endings_and_outer_whitespace() {
        let expected = Expectation::exact(b"\na\r\nb\n");
        assert!(expected.matches(&normalize(b"a\nb\r\n\0")).unwrap());
        assert!(!expected.matches(&normalize(b"a\n b")).unwrap());
        assert_eq!(normalize(b"a\rb\r\nc"), b"a\rb\nc");
    }

    #[test]
    fn placeholders() {
        for (placeholder, good, bad) in [
            ("%e", &["/"][..], &["\\"][..]),
            ("%s", &["a b"], &["", "a\nb"]),
            ("%S", &["", "a b"], &["a\nb"]),
            ("%a", &["a\nb"], &[""]),
            ("%A", &["", "a\nb"], &[]),
            ("%w", &["", " \t\n"], &["a"]),
            ("%i", &["-1", "+1", "12"], &["", "1.0"]),
            ("%d", &["12"], &["-1", ""]),
            ("%x", &["fF09"], &["g"]),
            ("%f", &["1", "-1.5", ".5", "1e9", "+1.5E-7"], &["1.", ".", "e5"]),
            ("%c", &["x", "\n"], &["", "xy"]),
            ("%0", &["\0"], &["0"]),
        ] {
            for output in good {
                assert!(
                    format(&format!("<{placeholder}>"), &format!("<{output}>")),
                    "{placeholder} {output:?}"
                );
            }
            for output in bad {
                assert!(
                    !format(&format!("<{placeholder}>"), &format!("<{output}>")),
                    "{placeholder} {output:?}"
                );
            }
        }
    }

    #[test]
    fn other_text_is_literal() {
        assert!(format("a.b(c) 100% {x} [%d] %%s", "a.b(c) 100% {x} [5] %abc"));
        assert!(!format("a.b", "axb"));
        assert!(format("#%d {main} é", "#0 {main} é"));
        assert!(format("50%", "50%"));
    }

    #[test]
    fn regex_sections() {
        assert!(format("a.%r(b|c)%r.%d", "a.c.7"));
        assert!(!format("a.%r(b|c)%r.%d", "a.d.7"));
        // Alternatives stay inside the section.
        assert!(!format("x %ra|b%r y", "x a"));
        // Placeholders work inside a section too, and an unbalanced tag is text.
        assert!(format("%r(%d|n)%r", "12"));
        assert!(format("a%rb", "a%rb"));
        assert!(format("a%r\\0%rb", "a\0b"));
    }

    #[test]
    fn text_that_must_not_follow() {
        // ext/zip/tests/bug76524.phpt
        let expected = Expectation::regex(b"^ok((?!memory leaks detected).)*$");
        assert_eq!(expected.matches(b"ok"), Ok(true));
        assert_eq!(expected.matches(b"ok\nmore"), Ok(true));
        assert_eq!(expected.matches(b"ok\n1 memory leaks detected"), Ok(false));
        assert_eq!(expected.matches(b"no"), Ok(false));
        assert!(Expectation::regex(b"(?=a)b").matches(b"b").is_err());
    }

    #[test]
    fn output_is_bytes() {
        let expected = Expectation::format(b"\xFF%s\xE9");
        assert!(expected.matches(b"\xFF\xC3\x28\xE9").unwrap());
        assert!(Expectation::format(b"%c").matches(b"\xE9").unwrap());
    }

    #[test]
    fn pcre_patterns() {
        assert!(regex(r"#0 {main} x{2}", b"#0 {main} xx"));
        assert!(regex(r"\<a\>[[(]\/", b"<a>[/"));
        assert!(regex(r"[]a]+[^]]", b"]a]b"));
        assert!(regex(r"[[:digit:]&&x]+", b"1&x"));
        assert!(regex(r"\012", b"\n"));
        assert!(regex("a|b", b"ac") && !regex("(a|b)", b"ac"));
    }

    #[test]
    fn unusable_pattern_is_an_error() {
        assert!(Expectation::regex(b"(a").matches(b"a").is_err());
    }

    #[test]
    fn align_keeps_only_real_differences() {
        let expected = Expectation::format(b"a %d\nb\nc %s");
        assert_eq!(expected.align(b"a 1\nX\nY\nc z"), b"a %d\nX\nY\nc %s");
        assert_eq!(expected.align(b""), b"");
    }
}
