use super::view::HotkeyUnitRowIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitRowIconModel {
    pub icon_url: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&HotkeyUnitRowIconView> for HotkeyUnitRowIconModel {
    fn from(view: &HotkeyUnitRowIconView) -> Self {
        let HotkeyUnitRowIconView { icon_url, alt } = view.clone();
        Self { icon_url, alt }
    }
}

impl Layer for HotkeyUnitRowIconModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitRowIconModel {
    type View = HotkeyUnitRowIconView;
}
