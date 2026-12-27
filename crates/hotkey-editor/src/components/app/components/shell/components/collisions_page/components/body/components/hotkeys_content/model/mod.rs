use super::view::HotkeysContentView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeysContentModel {
    pub units: Vec<HotkeyUnitView>,
}

impl From<&HotkeysContentView> for HotkeysContentModel {
    fn from(view: &HotkeysContentView) -> Self {
        let HotkeysContentView { units } = view.clone();
        Self { units }
    }
}

impl Layer for HotkeysContentModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeysContentModel {
    type View = HotkeysContentView;
}
