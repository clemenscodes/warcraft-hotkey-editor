use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct BindingCount {
    pub ability_count: usize,
    pub command_count: usize,
}

impl Layer for BindingCount {
    type Layer = ApplicationLayer;
}

impl ReadModel for BindingCount {}
