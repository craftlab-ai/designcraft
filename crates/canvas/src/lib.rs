use designcraft_tokens::DesignTokens;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Desktop,
    Mobile,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiNodeKind {
    Header { title: String },
    Hero { headline: String, subtitle: String, cta: String },
    Card { title: String, body: String },
    Button { label: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiNode {
    pub id: u64,
    pub kind: UiNodeKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    pub id: u64,
    pub name: String,
    pub device: DeviceKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub nodes: Vec<UiNode>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlowLink {
    pub from_screen: u64,
    pub to_screen: u64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasProject {
    pub name: String,
    pub tokens: DesignTokens,
    pub screens: Vec<Screen>,
    pub flows: Vec<FlowLink>,
    next_id: u64,
}

impl CanvasProject {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tokens: DesignTokens::default(),
            screens: Vec::new(),
            flows: Vec::new(),
            next_id: 1,
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}
