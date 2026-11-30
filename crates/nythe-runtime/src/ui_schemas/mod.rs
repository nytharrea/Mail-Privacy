//! Data-driven UI schemas for Settings, Command Hub, Manage Alias Inspector,
//! and Account Summary sheets owned by Rust.
//!
//! Native frontends render these typed sections and rows directly without duplicating
//! static descriptions, web-session capability locks, or state-to-copy branches.

mod actions;
mod settings;
mod sheets;

#[cfg(test)]
mod tests;

pub use actions::*;
pub use settings::*;
pub use sheets::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRowSchema {
    pub action_key: String,
    pub title: String,
    pub description: String,
    pub start_icon_key: String,
    pub end_icon_key: Option<String>,
    pub icon_tone: String,
    pub accent_tone: Option<String>,
    pub trailing_badge: Option<String>,
    pub is_switch: bool,
    pub switch_checked: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusPillSchema {
    pub label: String,
    pub tone: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialCardSchema {
    pub id: String,
    pub title: String,
    pub id_line: String,
    pub meta_line: String,
    pub delete_prompt: String,
}
