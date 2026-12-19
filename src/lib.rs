//! Meadow desktop application.

/// Desktop application entry point.
pub mod app;
/// Leaf and dew engraving for the scene's button.
pub mod emblem;
/// Deterministic scenery. Positions are in metres, with positive Z into the meadow.
mod landscape;
/// GPU renderer and adapter selection.
mod renderer;
/// Scene timing and pointer interaction.
mod state;
mod types;

pub use types::Result;
