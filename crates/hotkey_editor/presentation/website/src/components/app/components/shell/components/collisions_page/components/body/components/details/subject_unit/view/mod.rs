use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SubjectUnitView {
    pub unit_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    #[props(into)]
    pub name: String,
}

impl Layer for SubjectUnitView {
    type Layer = PresentationLayer;
}

impl View for SubjectUnitView {}
