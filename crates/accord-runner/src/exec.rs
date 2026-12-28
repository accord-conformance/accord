use std::io::{self, PipeReader, Read, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// A runaway test must not use up the memory of the machine.
const MAX_OUTPUT: usize = 64 << 20;

/// Which streams the harness connects to the program (lines 2080-2089).
#[derive(Clone, Copy, Debug)]
pub struct Capture {
    pub stdin: bool,
    pub stdout: bool,
    pub stderr: bool,
}

#[derive(Debug)]
pub struct Output {
    /// Standard output, together with standard error when both are captured.
    pub data: Vec<u8>,
    /// `None` when the time or output limit was reached.
    pub status: Option<ExitStatus>,
    pub duration: Duration,
}

impl Output {
    /// The signal that ended the program, also when a shell reported it as 128 + n
    /// (lines 1402-1405).
    pub fn signal(&self) -> Option<i32> {
        let status = self.status?;
        status
            .signal()
            .or_else(|| status.code().filter(|c| (129..160).contains(c)).map(|c| c - 128))
    }

    pub fn code(&self) -> Option<i32> {
        self.status?.code()
    }
}

/// Runs a program until it exits and closes its output, like `system_with_timeout`
/// (lines 1300-1413), but `timeout` limits the whole run and not each pause.
pub fn run(
    command: &mut Command,
    input: &[u8],
    capture: Capture,
    timeout: Duration,
) -> io::Result<Output> {
    let start = Instant::now();
    let deadline = start + timeout;
    let (reader, writer) = io::pipe()?;
    command.stdin(if capture.stdin { Stdio::piped() } else { Stdio::null() });
    command.stdout(if capture.stdout { writer.try_clone()?.into() } else { Stdio::null() });
    // Standard error is part of the output only when both are captured or it is alone.
    command.stderr(if capture.stderr { writer.try_clone()?.into() } else { Stdio::null() });
    // Its own process group, so that a timeout also ends what the test started.
    let mut child = command.process_group(0).spawn()?;
    // Close our copies of the write end, or the reader would never see the end.
    command.stdout(Stdio::null()).stderr(Stdio::null());
    drop(writer);

    if let Some(mut stdin) = child.stdin.take() {
        let input = input.to_vec();
        // A program may exit without reading its input.
        thread::spawn(move || drop(stdin.write_all(&input)));
    }

    let mut data = Vec::new();
    let chunks = read_in_background(reader);
    let complete = loop {
        match chunks.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(chunk) => data.extend_from_slice(&chunk),
            Err(RecvTimeoutError::Disconnected) => break true,
            Err(RecvTimeoutError::Timeout) => break false,
        }
        if data.len() > MAX_OUTPUT {
            break false;
        }
    };
    let status = if complete { wait_until(&mut child, deadline)? } else { None };
    if status.is_none() {
        kill_group(&mut child)?;
    }
    Ok(Output { data, status, duration: start.elapsed() })
}

fn read_in_background(mut reader: PipeReader) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::sync_channel(16);
    thread::spawn(move || {
        let mut buffer = [0; 8192];
        while let Ok(length @ 1..) = reader.read(&mut buffer) {
            if sender.send(buffer[..length].to_vec()).is_err() {
                break;
            }
        }
    });
    receiver
}

fn wait_until(child: &mut Child, deadline: Instant) -> io::Result<Option<ExitStatus>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(1));
    }
}

fn kill_group(child: &mut Child) -> io::Result<()> {
    let group = format!("-{}", child.id());
    Command::new("kill").args(["-KILL", "--", &group]).stderr(Stdio::null()).status()?;
    child.kill()?;
    child.wait()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Capture = Capture { stdin: true, stdout: true, stderr: true };

    fn sh(script: &str, input: &[u8], capture: Capture, ms: u64) -> Output {
        run(Command::new("sh").args(["-c", script]), input, capture, Duration::from_millis(ms))
            .unwrap()
    }

    #[test]
    fn merges_streams_in_order() {
        let output = sh("cat; echo b >&2; echo c; exit 3", b"a\n", ALL, 10_000);
        assert_eq!((output.data.as_slice(), output.code()), (&b"a\nb\nc\n"[..], Some(3)));
    }

    #[test]
    fn captures_one_stream() {
        let only = |stdout, stderr| {
            sh("echo o; echo e >&2", b"", Capture { stdin: false, stdout, stderr }, 10_000)
        };
        let output = only(true, false);
        assert_eq!(output.data, b"o\n");
        assert!(output.duration < Duration::from_secs(5));
        assert_eq!(only(false, true).data, b"e\n");
    }

    #[test]
    fn large_input_and_output_do_not_block() {
        let input = vec![b'x'; 1 << 20];
        assert_eq!(sh("cat", &input, ALL, 10_000).data.len(), input.len());
        assert_eq!(sh("true", &input, ALL, 10_000).code(), Some(0));
    }

    #[test]
    fn timeout_ends_the_whole_group() {
        let output = sh("echo a; sleep 30 & sleep 30", b"", ALL, 300);
        assert_eq!((output.data.as_slice(), output.status), (&b"a\n"[..], None));
        assert!(output.duration < Duration::from_secs(5));
    }

    #[test]
    fn signals() {
        assert_eq!(sh("kill -SEGV $$", b"", ALL, 10_000).signal(), Some(11));
        assert_eq!(sh("exit 139", b"", ALL, 10_000).signal(), Some(11));
        assert_eq!(sh("exit 255", b"", ALL, 10_000).signal(), None);
    }
}
