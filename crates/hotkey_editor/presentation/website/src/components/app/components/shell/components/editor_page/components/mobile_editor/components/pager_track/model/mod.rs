use super::components::pager_page::PagerPageView;
use super::view::PagerTrackView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
