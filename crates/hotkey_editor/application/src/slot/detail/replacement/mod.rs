use crate::hotkey::HotkeyToken;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReplacementDetail {
    pub unit: ObjectIdentity,
    pub name: Option<String>,
    pub hotkey_token: Option<HotkeyToken>,
}

impl Layer for ReplacementDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for ReplacementDetail {}
