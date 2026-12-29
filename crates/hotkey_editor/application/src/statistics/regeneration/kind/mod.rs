use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum RegenerationType {
    #[default]
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationType {
    type Layer = ApplicationLayer;
}
