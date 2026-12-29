use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum DetailMark {
    PassiveIcon,
    InformationPurpose,
}

impl Layer for DetailMark {
    type Layer = ApplicationLayer;
}
