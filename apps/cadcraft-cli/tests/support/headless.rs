//! Exercise the headless library in a separate test process. The shipped CLI cannot serve MCP.
use std::process::Command;

use cadcraft_engine::file_access::AutomationRoots;

const ARGUMENTS: &str = "CADCRAFT_TEST_ROOT_ARGUMENTS";

pub fn child(args: &[impl AsRef<str>]) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
    cmd.args(["--exact", "headless::serve", "--nocapture", "--quiet"]).env(ARGUMENTS, serde_json::to_string(&args).unwrap());
    cmd
}

#[test]
fn serve() {
    let Ok(args) = std::env::var(ARGUMENTS) else { return };
    let args: Vec<String> = serde_json::from_str(&args).unwrap();
    let matches = cadcraft_cli::command().get_matches_from(["cadcraft-cli", "mcp"].into_iter().chain(args.iter().map(String::as_str)));
    let parsed = matches.subcommand_matches("mcp").unwrap();
    let paths = |name: &str| parsed.get_many::<String>(name).into_iter().flatten().cloned().collect::<Vec<_>>();
    let roots = AutomationRoots::with_roots(&paths("automation_read_root"), &paths("automation_write_root")).unwrap();
    // Initialize the normal CLI I/O hooks and settings without asking it to serve.
    let mut output = std::io::sink();
    assert_eq!(cadcraft_cli::run(["commands"], &mut output, &mut std::io::stderr()), 0);
    cadcraft_engine::settings_dir::set(parsed.get_one::<std::path::PathBuf>("config_dir").cloned());
    cadcraft_io::dwg_worker::allow_in_process();
    let backend = cadcraft_mcp::Headless::default().with_automation_roots(roots);
    cadcraft_mcp::Server::new(Box::new(backend)).serve(std::io::stdin().lock(), std::io::stdout().lock()).unwrap();
}
