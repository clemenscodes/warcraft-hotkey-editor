use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct CardSummaryView {
    #[props(into)]
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub selection_state: bool,
}

impl Layer for CardSummaryView {
    type Layer = PresentationLayer;
}

impl View for CardSummaryView {}
