use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SlotObjectIdView {
    pub object_id: ObjectIdentity,
}

impl Layer for SlotObjectIdView {
    type Layer = PresentationLayer;
}

impl View for SlotObjectIdView {}
