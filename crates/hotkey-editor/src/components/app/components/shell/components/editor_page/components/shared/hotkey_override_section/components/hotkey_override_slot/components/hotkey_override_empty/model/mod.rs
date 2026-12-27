use super::view::HotkeyOverrideEmptyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideEmptyModel {
    #[props(into)]
    pub message: String,
}

impl From<&HotkeyOverrideEmptyView> for HotkeyOverrideEmptyModel {
    fn from(view: &HotkeyOverrideEmptyView) -> Self {
        let HotkeyOverrideEmptyView { message } = view.clone();
        Self { message }
    }
}

impl Layer for HotkeyOverrideEmptyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideEmptyModel {
    type View = HotkeyOverrideEmptyView;
}
