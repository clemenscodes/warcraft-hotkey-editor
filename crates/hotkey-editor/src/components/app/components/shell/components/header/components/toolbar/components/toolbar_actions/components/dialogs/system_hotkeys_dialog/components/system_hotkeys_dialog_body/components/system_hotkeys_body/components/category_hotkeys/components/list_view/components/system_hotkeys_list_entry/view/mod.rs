use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysListEntryView {
    pub section_id: ObjectIdentity,
    pub comment: String,
}

impl Layer for SystemHotkeysListEntryView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysListEntryView {}
