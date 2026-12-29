use super::view::OverrideCardView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct OverrideCardModel {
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
    pub alternative_name_text: Option<String>,
    pub alternative_control_visibility: bool,
    pub alternative_hotkey_label: String,
    pub alternative_hotkey_edit_state: bool,
    pub alternative_token_specialty: bool,
    pub hotkey_alternative_position_click_handler: EventHandler<()>,
    pub alternative_hotkey_activate_handler: EventHandler<()>,
    pub upgrade_visibility: bool,
    pub upgrade_hotkey_label: String,
    pub upgrade_edit_state: bool,
    pub upgrade_token_specialty: bool,
    pub hotkey_upgrade_position_click_handler: EventHandler<()>,
    pub upgrade_hotkey_activate_handler: EventHandler<()>,
    pub tier_selector_visibility: bool,
    pub tier_label: String,
    pub previous_tier_handler: EventHandler<()>,
    pub next_tier_handler: EventHandler<()>,
}

impl From<&OverrideCardView> for OverrideCardModel {
    fn from(view: &OverrideCardView) -> Self {
        let OverrideCardView {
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
            alternative_name_text,
            alternative_control_visibility,
            alternative_hotkey_label,
            alternative_hotkey_edit_state,
            alternative_token_specialty,
            hotkey_alternative_position_click_handler,
            alternative_hotkey_activate_handler,
            upgrade_visibility,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_token_specialty,
            hotkey_upgrade_position_click_handler,
            upgrade_hotkey_activate_handler,
            tier_selector_visibility,
            tier_label,
            previous_tier_handler,
            next_tier_handler,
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
            alternative_name_text,
            alternative_control_visibility,
            alternative_hotkey_label,
            alternative_hotkey_edit_state,
            alternative_token_specialty,
            hotkey_alternative_position_click_handler,
            alternative_hotkey_activate_handler,
            upgrade_visibility,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_token_specialty,
            hotkey_upgrade_position_click_handler,
            upgrade_hotkey_activate_handler,
            tier_selector_visibility,
            tier_label,
            previous_tier_handler,
            next_tier_handler,
        }
    }
}

impl Layer for OverrideCardModel {
    type Layer = PresentationLayer;
}

impl Model for OverrideCardModel {
    type View = OverrideCardView;
}
