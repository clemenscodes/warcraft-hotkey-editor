use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct SlotButtonView {
    pub slot_label: String,
    pub section_id: WarcraftObjectId,
}

impl Layer for SlotButtonView {
    type Layer = PresentationLayer;
}

impl View for SlotButtonView {}
