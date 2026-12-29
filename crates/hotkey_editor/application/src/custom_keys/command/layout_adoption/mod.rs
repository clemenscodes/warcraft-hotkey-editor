use crate::custom_keys::command::KeysCommand;
use crate::grid::layout::GridLayout;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutAdoption {
    pub grid_layout: GridLayout,
}

impl Layer for LayoutAdoption {
    type Layer = ApplicationLayer;
}

impl KeysCommand for LayoutAdoption {
    type Outcome = usize;
}
