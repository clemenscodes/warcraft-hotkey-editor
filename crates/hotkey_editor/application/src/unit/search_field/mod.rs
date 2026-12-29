use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum SearchField {
    #[default]
    UnitName,
    Ability,
}

impl Layer for SearchField {
    type Layer = ApplicationLayer;
}
