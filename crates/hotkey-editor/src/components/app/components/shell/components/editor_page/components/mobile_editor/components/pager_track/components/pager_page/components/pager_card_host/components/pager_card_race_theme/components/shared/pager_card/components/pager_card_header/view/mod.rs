use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct PagerCardHeaderView {
    pub icon_url: Option<String>,
    pub name: String,
    pub unit_id: WarcraftObjectId,
}

impl Layer for PagerCardHeaderView {
    type Layer = PresentationLayer;
}

impl View for PagerCardHeaderView {}
