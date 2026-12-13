use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignTokens {
    pub primary: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub font_family: String,
    pub radius_md: f32,
    pub spacing_unit: f32,
}

impl Default for DesignTokens {
    fn default() -> Self {
        Self {
            primary: "#2563EB".into(),
            surface: "#0F172A".into(),
            text: "#F8FAFC".into(),
            muted: "#94A3B8".into(),
            font_family: "Inter".into(),
            radius_md: 12.0,
            spacing_unit: 8.0,
        }
    }
}
