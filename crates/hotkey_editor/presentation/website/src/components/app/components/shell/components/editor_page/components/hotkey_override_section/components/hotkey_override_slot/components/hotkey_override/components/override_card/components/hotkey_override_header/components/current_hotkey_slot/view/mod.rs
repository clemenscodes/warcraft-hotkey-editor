use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CurrentHotkeySlotView {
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

impl Layer for CurrentHotkeySlotView {
    type Layer = PresentationLayer;
}

impl View for CurrentHotkeySlotView {}
