use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AlternativeStateSectionView {
    pub alternative_name_text: Option<String>,
    pub alternative_control_visibility: bool,
    pub alternative_hotkey_label: String,
    pub alternative_hotkey_edit_state: bool,
    pub alternative_token_specialty: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl Layer for AlternativeStateSectionView {
    type Layer = PresentationLayer;
}

impl View for AlternativeStateSectionView {}
