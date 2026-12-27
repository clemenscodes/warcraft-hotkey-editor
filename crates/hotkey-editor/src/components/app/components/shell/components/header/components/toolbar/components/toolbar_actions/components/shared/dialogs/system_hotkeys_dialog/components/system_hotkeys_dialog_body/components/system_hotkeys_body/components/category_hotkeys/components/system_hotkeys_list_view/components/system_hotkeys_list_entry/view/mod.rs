use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysListEntryView {
    pub section_id: WarcraftObjectId,
    pub comment: String,
}

impl Layer for SystemHotkeysListEntryView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysListEntryView {}
