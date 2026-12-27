use super::view::AltStateSectionView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateSectionModel {
    pub alt_name_text: Option<String>,
    pub show_alt_controls: bool,
    pub alt_hotkey_label: String,
    pub alt_hotkey_edit_state: bool,
    pub alt_hotkey_is_special_token: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&AltStateSectionView> for AltStateSectionModel {
    fn from(view: &AltStateSectionView) -> Self {
        let AltStateSectionView {
            alt_name_text,
            show_alt_controls,
            alt_hotkey_label,
            alt_hotkey_edit_state,
            alt_hotkey_is_special_token,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            alt_name_text,
            show_alt_controls,
            alt_hotkey_label,
            alt_hotkey_edit_state,
            alt_hotkey_is_special_token,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for AltStateSectionModel {
    type Layer = PresentationLayer;
}

impl Model for AltStateSectionModel {
    type View = AltStateSectionView;
}
