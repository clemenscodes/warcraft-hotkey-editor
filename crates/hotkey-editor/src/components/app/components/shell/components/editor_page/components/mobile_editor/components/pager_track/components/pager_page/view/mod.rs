use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct PagerPageView {
    pub unit_ids: Vec<WarcraftObjectId>,
}

impl Layer for PagerPageView {
    type Layer = PresentationLayer;
}

impl View for PagerPageView {}
