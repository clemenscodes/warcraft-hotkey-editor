use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct OverrideCardView {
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

impl Layer for OverrideCardView {
    type Layer = PresentationLayer;
}

impl View for OverrideCardView {}
