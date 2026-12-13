use std::path::PathBuf;
use designcraft_canvas::CanvasProject;
use designcraft_engine::{Command, Engine};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum McpError {
    #[error("automation roots are required (--automation-read-root and --automation-write-root)")]
    MissingAutomationRoots,
    #[error("engine error: {0}")]
    Engine(#[from] designcraft_engine::EngineError),
}

#[derive(Debug, Clone)]
pub struct AutomationRoots {
    pub read_root: PathBuf,
    pub write_root: PathBuf,
}

impl AutomationRoots {
    pub fn validate(read_root: Option<PathBuf>, write_root: Option<PathBuf>) -> Result<Self, McpError> {
        let (Some(read_root), Some(write_root)) = (read_root, write_root) else {
            return Err(McpError::MissingAutomationRoots);
        };
        Ok(Self { read_root, write_root })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub name: &'static str,
    pub description: &'static str,
}

pub struct McpServer {
    pub roots: AutomationRoots,
    pub engine: Engine,
}

impl McpServer {
    pub fn new(roots: AutomationRoots, project: CanvasProject) -> Self {
        Self {
            roots,
            engine: Engine::new(project),
        }
    }

    pub fn tools() -> Vec<ToolDescriptor> {
        vec![
            ToolDescriptor { name: "ui_execute", description: "Execute a registered DesignCraft command on the infinite canvas" },
            ToolDescriptor { name: "ui_undo", description: "Undo last canvas change" },
            ToolDescriptor { name: "ui_redo", description: "Redo last undone canvas change" },
            ToolDescriptor { name: "ui_export_html", description: "Export a screen to clean HTML/CSS using active DesignTokens" },
        ]
    }

    pub fn execute_command(&mut self, cmd: Command) -> Result<Option<u64>, McpError> {
        Ok(self.engine.execute(cmd)?)
    }
}
