use super::view::AltStateControlsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateControlsModel {
    pub show: bool,
    pub hotkey_label: String,
    pub is_editing: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&AltStateControlsView> for AltStateControlsModel {
    fn from(view: &AltStateControlsView) -> Self {
        let AltStateControlsView {
            show,
            hotkey_label,
            is_editing,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            show,
            hotkey_label,
            is_editing,
            is_special,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for AltStateControlsModel {
    type Layer = PresentationLayer;
}

impl Model for AltStateControlsModel {
    type View = AltStateControlsView;
}
