use super::view::HotkeyUnitDetailBodyView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitDetailBodyModel {
    pub units: Vec<HotkeyUnitView>,
}

impl From<&HotkeyUnitDetailBodyView> for HotkeyUnitDetailBodyModel {
    fn from(view: &HotkeyUnitDetailBodyView) -> Self {
        let HotkeyUnitDetailBodyView { units } = view.clone();
        Self { units }
    }
}

impl Layer for HotkeyUnitDetailBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitDetailBodyModel {
    type View = HotkeyUnitDetailBodyView;
}

impl ddd::Layered for HotkeyUnitDetailBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for HotkeyUnitDetailBodyModel {
    type View = HotkeyUnitDetailBodyView;
}
