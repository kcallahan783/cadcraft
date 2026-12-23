//! Legacy MCP options are parsed, but no mode may serve or contact an agent.
use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};

const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#;
const CIRCLE: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"execute","arguments":{"command":"circle","params":{"center":[5,5],"radius":2}}}}"#;

fn mcp(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cadcraft-cli"))
        .arg("mcp")
        .args(args)
        // No settings folder: plain `mcp` can't find a window and serves headless, whatever the
        // ArtCraft Launcher's switch says on this computer.
        .env("CADCRAFT_CONFIG_DIR", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn cadcraft-cli");
    if let Some(mut stdin) = child.stdin.take() {
        // The process may exit before reading stdin (that is the point); ignore a broken pipe.
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait_with_output().expect("wait for cadcraft-cli")
}

#[test]
fn connect_without_address_fails_before_serving() {
    let input = format!("{INIT}\n{CIRCLE}\n");
    // clap names an unknown flag rather than the value it left missing.
    for (args, named) in
        [(&["--connect"][..], "--connect <HOST:PORT>"), (&["--connect", ""], "--connect <HOST:PORT>"), (&["--connect", "--foo"], "'--foo'")]
    {
        let out = mcp(args, &input);
        assert_eq!(out.status.code(), Some(2), "{args:?} is a usage error");
        assert!(out.stdout.is_empty(), "{args:?} must not answer MCP requests: {}", String::from_utf8_lossy(&out.stdout));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(named), "{args:?}: {err}");
    }
}

fn refused(args: &[&str]) {
    let out = mcp(args, &format!("{INIT}\n{CIRCLE}\n"));
    assert_eq!(out.status.code(), Some(1), "{args:?}");
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("MCP is disabled"));
}

#[test]
fn no_connect_cannot_fall_back_to_headless() {
    refused(&[]);
    refused(&["--headless"]);
    refused(&["--when-closed", "launch"]);
}

#[test]
fn connect_refused_before_any_tcp_handshake() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    refused(&["--connect", &addr]);
    refused(&["--connect", &addr, "--lazy"]);
    refused(&["--connect", &addr, "--launch"]);
    assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
}

#[test]
fn connect_to_closed_port_fails_before_dialing() {
    refused(&["--connect", "127.0.0.1:1"]);
}
