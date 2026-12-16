use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

fn rcatt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rcatt"))
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let dir = env::temp_dir().join(format!(
                "rcatt-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => panic!("create {dir:?}: {err}"),
            }
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn with_input(command: &mut Command, input: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn assert_output(output: Output, expected: &[u8]) {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(output.stdout, expected);
}

#[test]
fn no_arguments_copy_stdin_exactly() {
    assert_output(
        with_input(&mut rcatt(), b"abc\0\xff\r\nlast line"),
        b"abc\0\xff\r\nlast line",
    );
    assert_output(with_input(&mut rcatt(), b""), b"");
}

#[test]
fn combines_files_and_explicit_stdin_in_operand_order() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("first file"), b"A\x00").unwrap();
    fs::write(fixture.0.join("last"), b"Z").unwrap();
    let mut command = rcatt();
    command
        .current_dir(&fixture.0)
        .args(["first file", "-", "-", "last"]);
    assert_output(with_input(&mut command, b"B\xff"), b"A\x00B\xffZ");
}

#[test]
fn delimiter_allows_dash_prefixed_file_names() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("--help"), b"file, not help").unwrap();
    let output = rcatt()
        .current_dir(&fixture.0)
        .args(["--", "--help"])
        .output()
        .unwrap();
    assert_output(output, b"file, not help");
}

#[cfg(unix)]
#[test]
fn accepts_non_utf8_file_names() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let fixture = Fixture::new();
    let name = OsString::from_vec(b"data-\xff".to_vec());
    fs::write(fixture.0.join(&name), b"opaque file name").unwrap();
    let output = rcatt().current_dir(&fixture.0).arg(name).output().unwrap();
    assert_output(output, b"opaque file name");
}

#[test]
fn reports_a_missing_file_and_stops() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("before"), b"already copied").unwrap();
    fs::write(fixture.0.join("after"), b"must not copy").unwrap();
    let output = rcatt()
        .current_dir(&fixture.0)
        .args(["before", "missing", "after"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(output.stdout, b"already copied");
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot open \"missing\""));
}

#[cfg(unix)]
#[test]
fn reports_an_unreadable_directory_operand() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.0.join("directory")).unwrap();
    let output = rcatt()
        .current_dir(&fixture.0)
        .arg("directory")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("\"directory\""));
}

#[test]
fn rejects_an_unknown_option_without_copying() {
    let output = rcatt().arg("--not-an-option").output().unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("unknown option") && error.contains("--help"));
}

#[test]
fn prints_help_and_version() {
    for arg in ["-h", "--help"] {
        let help = rcatt().arg(arg).output().unwrap();
        assert!(help.status.success(), "{help:?}");
        assert!(help.stderr.is_empty(), "{help:?}");
        assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: rcatt"));
    }
    let version = concat!("rcatt ", env!("CARGO_PKG_VERSION"), "\n");
    for arg in ["-V", "--version"] {
        assert_output(rcatt().arg(arg).output().unwrap(), version.as_bytes());
    }
}

#[cfg(unix)]
#[test]
fn exits_quietly_when_downstream_closes_the_pipe() {
    let fixture = Fixture::new();
    let path = fixture.0.join("large");
    fs::write(&path, vec![b'x'; 2 * 1024 * 1024]).unwrap();
    let mut child = rcatt()
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take().unwrap());
    assert_output(child.wait_with_output().unwrap(), b"");
}
