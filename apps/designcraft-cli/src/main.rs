use std::path::PathBuf;
use designcraft_canvas::{CanvasProject, DeviceKind, UiNodeKind};
use designcraft_engine::{Command, Engine};
use designcraft_export::export_screen_html;
use designcraft_mcp::{AutomationRoots, McpServer};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("mcp") => {
            let read_root = flag_value(&args, "--automation-read-root").map(PathBuf::from);
            let write_root = flag_value(&args, "--automation-write-root").map(PathBuf::from);
            match AutomationRoots::validate(read_root, write_root) {
                Ok(roots) => {
                    let _server = McpServer::new(roots, CanvasProject::new("mcp-canvas"));
                    let tools = serde_json::to_string_pretty(&McpServer::tools())
                        .unwrap_or_else(|_| "[]".into());
                    println!("{tools}");
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            }
        }
        Some("sample-html") => {
            let mut engine = Engine::new(CanvasProject::new("demo-app"));
            if let Ok(Some(screen_id)) = engine.execute(Command::AddScreen {
                name: "Landing".into(),
                device: DeviceKind::Desktop,
                x: 0.0,
                y: 0.0,
            }) {
                let _ = engine.execute(Command::AddNode {
                    screen_id,
                    kind: UiNodeKind::Hero {
                        headline: "DesignCraft".into(),
                        subtitle: "Infinite canvas UI studio in native Rust".into(),
                        cta: "Get Started".into(),
                    },
                });
                if let Some(screen) = engine.project().screens.first() {
                    print!("{}", export_screen_html(engine.project(), screen));
                }
            }
        }
        _ => {
            println!("designcraft-cli\n\nCommands:\n  sample-html   Emit a sample screen HTML headlessly\n  mcp           Start MCP server (requires --automation-read-root and --automation-write-root)");
        }
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}
