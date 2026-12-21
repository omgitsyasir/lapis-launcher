//! Shell layout, contextual drawer, command palette, and application route views.

pub mod add_game;
pub mod artwork;
pub mod command_palette;
pub mod detail;
pub mod drawer;
pub mod home;
pub mod install_wizard;
pub mod launch_options;
pub mod launch_picker;
pub mod library;
pub mod onboarding;
mod palette_model;
pub mod save_tree;
pub mod scripts;
pub mod search;
pub mod settings;
pub mod shell;
pub mod toast_center;
pub mod tools;
pub mod transfer_enqueue;
pub mod transfers;
pub mod update_modal;

pub use shell::ShellView;
