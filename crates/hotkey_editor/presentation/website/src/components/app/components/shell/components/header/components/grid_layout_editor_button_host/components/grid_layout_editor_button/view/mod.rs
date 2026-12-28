use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorButtonView {
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for GridLayoutEditorButtonView {
    type Layer = PresentationLayer;
}

impl View for GridLayoutEditorButtonView {}
