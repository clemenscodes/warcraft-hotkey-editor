use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct ObjectIdCaptionView {
    pub unit_id: WarcraftObjectId,
    pub selection_state: bool,
}

impl Layer for ObjectIdCaptionView {
    type Layer = PresentationLayer;
}

impl View for ObjectIdCaptionView {}
