use crate::{types::Result, view::View};

// Keep the event small even though the view owns the entire renderer.
pub type ViewReady = Result<Box<View>>;
