use crate::grid::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutSelection {
    pub grid_layout: GridLayout,
}

impl Layer for LayoutSelection {
    type Layer = ApplicationLayer;
}
