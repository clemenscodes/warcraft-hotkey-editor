use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hotkey_editor_core_grid_layout as core_layout;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridLayoutError {
    error: core_layout::error::GridLayoutError,
}

impl Layer for GridLayoutError {
    type Layer = ApplicationLayer;
}

impl From<core_layout::error::GridLayoutError> for GridLayoutError {
    fn from(error: core_layout::error::GridLayoutError) -> Self {
        Self { error }
    }
}

impl fmt::Display for GridLayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl std::error::Error for GridLayoutError {}
