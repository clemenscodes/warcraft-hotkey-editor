use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::ArmorFigure as Armor;

#[derive(Props, Clone, PartialEq)]
pub struct ArmorRowView {
    pub value: Armor,
}

impl Layer for ArmorRowView {
    type Layer = PresentationLayer;
}

impl View for ArmorRowView {}
