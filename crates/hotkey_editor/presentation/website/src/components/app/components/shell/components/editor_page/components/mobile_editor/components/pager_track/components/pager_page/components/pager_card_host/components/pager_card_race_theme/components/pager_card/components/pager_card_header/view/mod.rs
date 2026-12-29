use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardHeaderView {
    pub icon_address: Option<String>,
    #[props(into)]
    pub name: String,
    pub unit_identity: ObjectIdentity,
}

impl Layer for PagerCardHeaderView {
    type Layer = PresentationLayer;
}

impl View for PagerCardHeaderView {}
