use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LevelDetail {
    pub names: Vec<String>,
    pub ubertips: Vec<String>,
    pub icon_count: usize,
}

impl Layer for LevelDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for LevelDetail {}
