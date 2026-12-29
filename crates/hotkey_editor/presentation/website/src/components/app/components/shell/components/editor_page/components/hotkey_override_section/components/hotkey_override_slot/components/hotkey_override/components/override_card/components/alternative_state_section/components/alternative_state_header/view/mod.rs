use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AlternativeStateHeaderView {
    pub alternative_name_text: Option<String>,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub special_state: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl Layer for AlternativeStateHeaderView {
    type Layer = PresentationLayer;
}

impl View for AlternativeStateHeaderView {}
