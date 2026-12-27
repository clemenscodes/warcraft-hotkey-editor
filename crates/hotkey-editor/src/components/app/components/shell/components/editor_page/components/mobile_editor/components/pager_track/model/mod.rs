use super::components::pager_page::PagerPageView;
use super::view::PagerTrackView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PagerTrackModel {
    pub pages: Vec<PagerPageView>,
}

impl From<&PagerTrackView> for PagerTrackModel {
    fn from(view: &PagerTrackView) -> Self {
        let PagerTrackView { pages } = view.clone();
        Self { pages }
    }
}

impl Layer for PagerTrackModel {
    type Layer = PresentationLayer;
}

impl Model for PagerTrackModel {
    type View = PagerTrackView;
}
