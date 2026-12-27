use super::view::HotkeyPagerCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyPagerCardModel {
    pub unit: HotkeyUnitView,
}

impl From<&HotkeyPagerCardView> for HotkeyPagerCardModel {
    fn from(view: &HotkeyPagerCardView) -> Self {
        let HotkeyPagerCardView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for HotkeyPagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyPagerCardModel {
    type View = HotkeyPagerCardView;
}
