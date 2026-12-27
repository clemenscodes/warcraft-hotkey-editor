use super::view::HotkeyUnitDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitDetailModel {
    pub units: Vec<HotkeyUnitView>,
}

impl From<&HotkeyUnitDetailView> for HotkeyUnitDetailModel {
    fn from(view: &HotkeyUnitDetailView) -> Self {
        let HotkeyUnitDetailView { units } = view.clone();
        Self { units }
    }
}

impl Layer for HotkeyUnitDetailModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitDetailModel {
    type View = HotkeyUnitDetailView;
}
