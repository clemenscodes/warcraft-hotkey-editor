use crate::hotkey::HotkeyToken;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffStateDetail {
    pub name: Option<String>,
    pub description_lines: Vec<String>,
    pub hotkey_token: Option<HotkeyToken>,
}

impl Layer for OffStateDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for OffStateDetail {}
