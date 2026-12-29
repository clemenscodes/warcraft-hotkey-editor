use super::view::CurrentHotkeySlotView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CurrentHotkeySlotModel {
    pub hotkey_field_visibility: bool,
    pub hotkey_label: String,
    pub hotkey_edit_state: bool,
    pub token_specialty: bool,
    pub hotkey_activate_handler: EventHandler<()>,
    pub research_field_visibility: bool,
    pub research_label: String,
    pub research_edit_state: bool,
    pub research_token_specialty: bool,
    pub research_activate_handler: EventHandler<()>,
    pub information_state: bool,
}

impl From<&CurrentHotkeySlotView> for CurrentHotkeySlotModel {
    fn from(view: &CurrentHotkeySlotView) -> Self {
        let CurrentHotkeySlotView {
            hotkey_field_visibility,
            hotkey_label,
            hotkey_edit_state,
            token_specialty,
            hotkey_activate_handler,
            research_field_visibility,
            research_label,
            research_edit_state,
            research_token_specialty,
            research_activate_handler,
            information_state,
        } = view.clone();
        Self {
            hotkey_field_visibility,
            hotkey_label,
            hotkey_edit_state,
            token_specialty,
            hotkey_activate_handler,
            research_field_visibility,
            research_label,
            research_edit_state,
            research_token_specialty,
            research_activate_handler,
            information_state,
        }
    }
}

impl Layer for CurrentHotkeySlotModel {
    type Layer = PresentationLayer;
}

impl Model for CurrentHotkeySlotModel {
    type View = CurrentHotkeySlotView;
}
