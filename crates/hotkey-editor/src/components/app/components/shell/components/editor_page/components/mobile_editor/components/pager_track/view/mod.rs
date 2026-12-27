use super::components::pager_page::PagerPageView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PagerTrackView {
    pub pages: Vec<PagerPageView>,
}

impl Layer for PagerTrackView {
    type Layer = PresentationLayer;
}

impl View for PagerTrackView {}
