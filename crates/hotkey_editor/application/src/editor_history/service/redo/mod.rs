use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Redo;

impl Layer for Redo {
    type Layer = ApplicationLayer;
}
