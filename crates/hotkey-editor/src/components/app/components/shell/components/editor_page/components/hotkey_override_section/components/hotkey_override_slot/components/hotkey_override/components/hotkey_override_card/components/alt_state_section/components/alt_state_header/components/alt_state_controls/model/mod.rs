use super::view::AltStateControlsView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateControlsModel {
    pub show: bool,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&AltStateControlsView> for AltStateControlsModel {
    fn from(view: &AltStateControlsView) -> Self {
        let AltStateControlsView {
            show,
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            show,
            hotkey_label,
            edit_state,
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
