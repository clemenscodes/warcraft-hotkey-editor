use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct SlotObjectIdView {
    pub object_id: WarcraftObjectId,
}

impl Layer for SlotObjectIdView {
    type Layer = PresentationLayer;
}

impl View for SlotObjectIdView {}
