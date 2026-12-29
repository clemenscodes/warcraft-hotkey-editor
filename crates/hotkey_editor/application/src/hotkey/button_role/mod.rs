use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ButtonRole {
    #[default]
    OnButton,
    OffButton,
    ResearchButton,
}

impl Layer for ButtonRole {
    type Layer = ApplicationLayer;
}
