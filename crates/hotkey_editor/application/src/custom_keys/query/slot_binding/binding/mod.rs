use crate::key::KeyCode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotBinding {
    pub label: String,
    pub key_code: KeyCode,
    pub colliding_names: Vec<String>,
    pub key_conflicts: BTreeMap<KeyCode, Vec<String>>,
}

impl Layer for SlotBinding {
    type Layer = ApplicationLayer;
}

impl ReadModel for SlotBinding {}
