use crate::race::Race;
use crate::slot::IconPath;
use crate::unit::UnitMode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GameObject {
    pub name: Option<String>,
    pub icon: Option<IconPath>,
    pub race: Option<Race>,
    pub mode: Option<UnitMode>,
}

impl Layer for GameObject {
    type Layer = ApplicationLayer;
}

impl ReadModel for GameObject {}
