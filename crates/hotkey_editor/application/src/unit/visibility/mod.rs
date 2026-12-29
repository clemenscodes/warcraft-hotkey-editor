use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitVisibility {
    pub has_placeholders: bool,
    pub has_variants: bool,
}

impl Layer for UnitVisibility {
    type Layer = ApplicationLayer;
}
