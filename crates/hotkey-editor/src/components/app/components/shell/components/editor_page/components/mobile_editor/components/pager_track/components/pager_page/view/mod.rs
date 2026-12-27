use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

/// The units one page of the pager shows side by side: one on a phone or a
/// tablet, two on a laptop.
#[derive(Clone, PartialEq)]
pub struct PagerPageView {
    pub unit_ids: Vec<WarcraftObjectId>,
}

impl Layer for PagerPageView {
    type Layer = PresentationLayer;
}

impl View for PagerPageView {}
