use super::view::HotkeyPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyPagerCardHostModel {
    pub unit: HotkeyUnitView,
}

impl From<&HotkeyPagerCardHostView> for HotkeyPagerCardHostModel {
    fn from(view: &HotkeyPagerCardHostView) -> Self {
        let HotkeyPagerCardHostView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for HotkeyPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyPagerCardHostModel {
    type View = HotkeyPagerCardHostView;
}
