use super::components::pager_page::PagerPageView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct PagerTrackView {
    pub pages: Vec<PagerPageView>,
}

impl Layer for PagerTrackView {
    type Layer = PresentationLayer;
}

impl View for PagerTrackView {}
