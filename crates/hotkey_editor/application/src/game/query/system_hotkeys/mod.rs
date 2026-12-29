use crate::system_hotkey::SystemHotkey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkeysQuery;

impl Layer for SystemHotkeysQuery {
    type Layer = ApplicationLayer;
}

impl Query for SystemHotkeysQuery {
    type Output = Vec<SystemHotkey>;
}
