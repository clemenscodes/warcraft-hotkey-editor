use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SlotKeyLabelView {
    pub label: String,
    pub conflict: bool,
}

impl Layer for SlotKeyLabelView {
    type Layer = PresentationLayer;
}

impl View for SlotKeyLabelView {}
