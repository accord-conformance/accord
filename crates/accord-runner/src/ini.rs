use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use accord_phpt::trim;

/// The settings every test starts from (lines 269-309), in the same order.
const DEFAULTS: &str = "\
output_handler=
open_basedir=
disable_functions=
output_buffering=Off
error_reporting=30719
fatal_error_backtraces=Off
display_errors=1
display_startup_errors=1
error_include_args=0
log_errors=0
html_errors=0
track_errors=0
report_zend_debug=0
docref_root=
docref_ext=.html
error_prepend_string=
error_append_string=
auto_prepend_file=
auto_append_file=
ignore_repeated_errors=0
precision=14
serialize_precision=-1
memory_limit=128M
opcache.fast_shutdown=0
opcache.file_update_protection=0
opcache.revalidate_freq=0
opcache.jit_hot_loop=1
opcache.jit_hot_func=1
opcache.jit_hot_return=1
opcache.jit_hot_side_exit=1
opcache.jit_max_root_traces=100000
opcache.jit_max_side_traces=100000
opcache.jit_max_exit_counters=100000
opcache.protect_memory=1
zend.assertions=1
zend.exception_ignore_args=0
zend.exception_string_param_max_len=15
short_open_tag=0
date.timezone=UTC";

/// INI entries in the order they were first set.
#[derive(Clone, Debug)]
pub struct Ini(Vec<(Vec<u8>, Vec<u8>)>);

impl Default for Ini {
    fn default() -> Self {
        let mut ini = Self(Vec::new());
        ini.merge(DEFAULTS.as_bytes());
        ini
    }
}

impl Ini {
    /// The defaults after `text`, as in lines 2222-2281.
    pub fn with(text: &str) -> Self {
        let mut ini = Self(Vec::new());
        ini.merge(text.as_bytes());
        ini.merge(DEFAULTS.as_bytes());
        ini
    }

    /// Adds `name=value` lines. A later value replaces an earlier one, except that
    /// extensions add up (lines 3240-3259).
    pub fn merge(&mut self, text: &[u8]) {
        for line in text.split(|b| b"\r\n".contains(b)) {
            let Some(at) = line.iter().position(|b| *b == b'=') else { continue };
            let (name, value) = (trim(&line[..at]), trim(&line[at + 1..]).to_vec());
            let is_list = matches!(name, b"extension" | b"zend_extension");
            match self.0.iter_mut().find(|(n, _)| n == name) {
                Some(entry) if !is_list => entry.1 = value,
                _ => self.0.push((name.to_vec(), value)),
            }
        }
    }

    /// Lines 3290-3302.
    pub fn arguments(&self, flag: &str) -> Vec<OsString> {
        let entry = |(name, value): &(Vec<u8>, Vec<u8>)| [name.as_slice(), b"=", value].concat();
        self.0.iter().flat_map(|e| [flag.into(), OsString::from_vec(entry(e))]).collect()
    }

    /// The same as shell text, for tests that start the engine themselves (lines 3261-3288).
    pub fn shell_arguments(&self, flag: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, value) in &self.0 {
            out.extend_from_slice(format!(" {flag} \"").as_bytes());
            out.extend_from_slice(name);
            out.push(b'=');
            for byte in value {
                if b"'\"\\".contains(byte) {
                    out.push(b'\\');
                }
                out.push(*byte);
            }
            out.push(b'"');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_values_replace_earlier_ones_in_place() {
        let mut ini = Ini(Vec::new());
        ini.merge(b"a = 1\r\nb=x=y\nnot a setting\nextension=p\nextension=q\na=2");
        let arguments = ini.arguments("-d");
        assert_eq!(
            arguments,
            ["-d", "a=2", "-d", "b=x=y", "-d", "extension=p", "-d", "extension=q"]
        );
    }

    #[test]
    fn shell_arguments_are_escaped() {
        let mut ini = Ini(Vec::new());
        ini.merge(b"a=\"x\\y\"");
        assert_eq!(ini.shell_arguments("-d"), br#" -d "a=\"x\\y\"""#);
    }
}
