use crate::slot::IconPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitProfile {
    pub name: String,
    pub icon: Option<IconPath>,
    pub description: String,
    pub has_hero_attributes: bool,
}

impl Layer for UnitProfile {
    type Layer = ApplicationLayer;
}

impl ReadModel for UnitProfile {}
