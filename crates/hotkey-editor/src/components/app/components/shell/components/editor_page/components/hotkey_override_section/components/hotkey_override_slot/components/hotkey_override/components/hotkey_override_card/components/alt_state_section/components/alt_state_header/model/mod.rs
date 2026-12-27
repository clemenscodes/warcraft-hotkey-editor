use super::view::AltStateHeaderView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateHeaderModel {
    pub alt_name_text: Option<String>,
    pub show: bool,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&AltStateHeaderView> for AltStateHeaderModel {
    fn from(view: &AltStateHeaderView) -> Self {
        let AltStateHeaderView {
            alt_name_text,
            show,
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            alt_name_text,
            show,
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for AltStateHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for AltStateHeaderModel {
    type View = AltStateHeaderView;
}
