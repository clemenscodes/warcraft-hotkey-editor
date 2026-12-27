use super::view::HotkeyUnitRowIconHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitRowIconHostModel {
    pub icon_url: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&HotkeyUnitRowIconHostView> for HotkeyUnitRowIconHostModel {
    fn from(view: &HotkeyUnitRowIconHostView) -> Self {
        let HotkeyUnitRowIconHostView { icon_url, alt } = view.clone();
        Self { icon_url, alt }
    }
}

impl Layer for HotkeyUnitRowIconHostModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUnitRowIconHostModel {
    type View = HotkeyUnitRowIconHostView;
}
