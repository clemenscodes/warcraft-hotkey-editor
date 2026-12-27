use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct ObjectIdCaptionView {
    pub unit_id: ObjectIdentity,
    pub selection_state: bool,
}

impl Layer for ObjectIdCaptionView {
    type Layer = PresentationLayer;
}

impl View for ObjectIdCaptionView {}
