use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct ObjectIdLabelView {
    pub unit_id: ObjectIdentity,
}

impl Layer for ObjectIdLabelView {
    type Layer = PresentationLayer;
}

impl View for ObjectIdLabelView {}
