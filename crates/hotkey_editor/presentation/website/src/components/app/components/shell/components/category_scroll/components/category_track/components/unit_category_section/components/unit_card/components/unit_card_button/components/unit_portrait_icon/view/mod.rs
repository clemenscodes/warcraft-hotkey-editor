use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPortraitIconView {
    pub icon_path: Option<IconAddress>,
    #[props(into)]
    pub display_name: String,
}

impl Layer for UnitPortraitIconView {
    type Layer = PresentationLayer;
}

impl View for UnitPortraitIconView {}
