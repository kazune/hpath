use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hpath"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn assert_paths(input: &[u8], expected: &[&[u8]]) {
    let output = run(&[], input);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let mut paths: Vec<_> = output
        .stdout
        .split_inclusive(|&byte| byte == b'\n')
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, expected);
}

#[test]
fn lists_paths_in_dags_and_cycles() {
    assert_paths(b"A B\nB C", &[b"A B C\n"]);
    let cycle_paths: &[&[u8]] = &[b"A B C\n", b"B C A\n", b"C A B\n"];
    assert_paths(b"A B\nB C\nC A\nA B\n", cycle_paths);
    assert_paths(b"C A\nA B\nB C\nA A\n", cycle_paths);
    assert_paths(b"A B A C B C C B", &[b"A B C\n", b"A C B\n"]);
}

#[test]
fn handles_empty_singleton_and_disconnected_graphs() {
    assert_paths(b"", &[b"\n"]);
    assert_paths(b" \t\n", &[b"\n"]);
    assert_paths(b"A A", &[b"A\n"]);

    let output = run(&[], b"A A B B");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn preserves_name_bytes_and_recognizes_only_the_specified_separators() {
    assert_paths(b"\xff\tA\r\n", &[b"\xff A\r\n"]);
}

#[test]
fn rejects_malformed_input_before_printing_paths() {
    for input in [b"A B\nC".as_slice(), b"A B\nC\0 D"] {
        let output = run(&[], input);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn accepts_only_standalone_information_options() {
    for option in ["--help", "--version"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_hpath"))
            .arg(option)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let output = child.wait_with_output().unwrap();
        drop(stdin);
        assert_eq!(output.status.code(), Some(0));
        assert!(!output.stdout.is_empty());
        assert!(output.stderr.is_empty());
    }

    for args in [
        &["-"][..],
        &["--"],
        &["graph.txt"],
        &["--help", "--version"],
        &["--version", "graph.txt"],
    ] {
        let output = run(args, b"");
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn closed_downstream_terminates_with_sigpipe() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::ExitStatusExt;

    let (reader, writer) = UnixStream::pair().unwrap();
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_hpath"))
        .stdin(Stdio::null())
        .stdout(Stdio::from(OwnedFd::from(writer)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(output.status.signal(), Some(libc::SIGPIPE));
    assert!(output.stderr.is_empty());
}
