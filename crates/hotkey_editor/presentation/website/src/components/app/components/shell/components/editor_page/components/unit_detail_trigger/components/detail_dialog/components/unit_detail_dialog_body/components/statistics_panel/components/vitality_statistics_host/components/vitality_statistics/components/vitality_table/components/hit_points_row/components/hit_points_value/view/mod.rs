use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::HitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsValueView {
    pub value: HitPoints,
}

impl Layer for HitPointsValueView {
    type Layer = PresentationLayer;
}

impl View for HitPointsValueView {}
