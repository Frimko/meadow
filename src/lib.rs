//! Meadow for desktop windows and browser canvases.

/// Native window and desktop event loop.
#[cfg(not(target_arch = "wasm32"))]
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
/// Shared frame rendering and input handling.
mod view;
/// Browser canvas and asynchronous WebAssembly startup.
#[cfg(target_arch = "wasm32")]
pub mod wasm;

#[cfg(not(target_arch = "wasm32"))]
pub use app::run;
pub use types::Result;
#[cfg(target_arch = "wasm32")]
pub use wasm::run;
