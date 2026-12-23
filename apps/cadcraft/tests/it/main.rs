//! The packaged entry point must reject both ways of requesting a control server.
use std::process::Command;

#[test]
fn control_is_refused_before_window_startup() {
    for from_env in [true, false] {
        let mut app = Command::new(env!("CARGO_BIN_EXE_cadcraft"));
        app.env("CADCRAFT_CONFIG_DIR", "").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
        if from_env {
            app.env("CADCRAFT_CONTROL_PORT", "7979");
        } else {
            app.env_remove("CADCRAFT_CONTROL_PORT").args(["--control", "7979"]);
        }
        let output = app.output().expect("launch desktop binary");
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{error}");
        assert!(error.contains("control server is disabled"), "{error}");
    }
}
