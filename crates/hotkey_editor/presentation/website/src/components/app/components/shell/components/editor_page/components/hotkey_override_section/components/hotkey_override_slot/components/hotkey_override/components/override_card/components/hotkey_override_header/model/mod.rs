use super::view::HotkeyOverrideHeaderView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideHeaderModel {
    pub name_text: String,
    pub object_identity: ObjectIdentity,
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

impl From<&HotkeyOverrideHeaderView> for HotkeyOverrideHeaderModel {
    fn from(view: &HotkeyOverrideHeaderView) -> Self {
        let HotkeyOverrideHeaderView {
            name_text,
            object_identity,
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
            name_text,
            object_identity,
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

impl Layer for HotkeyOverrideHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideHeaderModel {
    type View = HotkeyOverrideHeaderView;
}
