use designcraft_canvas::{CanvasProject, DeviceKind, FlowLink, Screen, UiNode, UiNodeKind};
use designcraft_tokens::DesignTokens;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("screen {0} not found")]
    ScreenNotFound(u64),
    #[error("nothing to undo")]
    NothingToUndo,
    #[error("nothing to redo")]
    NothingToRedo,
}

/// Single source of truth for GUI clicks, voice/chat prompts, CLI, and MCP.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command {
    AddScreen {
        name: String,
        device: DeviceKind,
        x: f32,
        y: f32,
    },
    AddNode {
        screen_id: u64,
        kind: UiNodeKind,
    },
    ConnectFlow {
        from_screen: u64,
        to_screen: u64,
        label: String,
    },
    UpdateTokens {
        tokens: DesignTokens,
    },
}

pub struct Engine {
    project: CanvasProject,
    undo_stack: Vec<CanvasProject>,
    redo_stack: Vec<CanvasProject>,
}

impl Engine {
    pub fn new(project: CanvasProject) -> Self {
        Self {
            project,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn project(&self) -> &CanvasProject {
        &self.project
    }

    pub fn execute(&mut self, cmd: Command) -> Result<Option<u64>, EngineError> {
        let snapshot = self.project.clone();
        let res = match cmd {
            Command::AddScreen { name, device, x, y } => {
                let id = self.project.alloc_id();
                let (width, height) = match device {
                    DeviceKind::Desktop => (1280.0, 800.0),
                    DeviceKind::Mobile => (390.0, 844.0),
                };
                self.project.screens.push(Screen {
                    id,
                    name,
                    device,
                    x,
                    y,
                    width,
                    height,
                    nodes: Vec::new(),
                });
                Ok(Some(id))
            }
            Command::AddNode { screen_id, kind } => {
                let id = self.project.alloc_id();
                let screen = self
                    .project
                    .screens
                    .iter_mut()
                    .find(|s| s.id == screen_id)
                    .ok_or(EngineError::ScreenNotFound(screen_id))?;
                screen.nodes.push(UiNode { id, kind });
                Ok(Some(id))
            }
            Command::ConnectFlow {
                from_screen,
                to_screen,
                label,
            } => {
                self.project.flows.push(FlowLink {
                    from_screen,
                    to_screen,
                    label,
                });
                Ok(None)
            }
            Command::UpdateTokens { tokens } => {
                self.project.tokens = tokens;
                Ok(None)
            }
        };

        if res.is_ok() {
            self.undo_stack.push(snapshot);
            self.redo_stack.clear();
        }
        res
    }

    pub fn undo(&mut self) -> Result<(), EngineError> {
        let prev = self.undo_stack.pop().ok_or(EngineError::NothingToUndo)?;
        let curr = std::mem::replace(&mut self.project, prev);
        self.redo_stack.push(curr);
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), EngineError> {
        let next = self.redo_stack.pop().ok_or(EngineError::NothingToRedo)?;
        let curr = std::mem::replace(&mut self.project, next);
        self.undo_stack.push(curr);
        Ok(())
    }
}
