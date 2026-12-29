use super::view::AlternativeStateSectionView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AlternativeStateSectionModel {
    pub alternative_name_text: Option<String>,
    pub alternative_control_visibility: bool,
    pub alternative_hotkey_label: String,
    pub alternative_hotkey_edit_state: bool,
    pub alternative_token_specialty: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl From<&AlternativeStateSectionView> for AlternativeStateSectionModel {
    fn from(view: &AlternativeStateSectionView) -> Self {
        let AlternativeStateSectionView {
            alternative_name_text,
            alternative_control_visibility,
            alternative_hotkey_label,
            alternative_hotkey_edit_state,
            alternative_token_specialty,
            position_click_handler,
            hotkey_activate_handler,
        } = view.clone();
        Self {
            alternative_name_text,
            alternative_control_visibility,
            alternative_hotkey_label,
            alternative_hotkey_edit_state,
            alternative_token_specialty,
            position_click_handler,
            hotkey_activate_handler,
        }
    }
}

impl Layer for AlternativeStateSectionModel {
    type Layer = PresentationLayer;
}

impl Model for AlternativeStateSectionModel {
    type View = AlternativeStateSectionView;
}
