use super::view::FilledIslandDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilledIslandDetailModel {
    pub island: IslandView,
}

impl From<&FilledIslandDetailView> for FilledIslandDetailModel {
    fn from(view: &FilledIslandDetailView) -> Self {
        let FilledIslandDetailView { island } = view.clone();
        Self { island }
    }
}

impl Layer for FilledIslandDetailModel {
    type Layer = PresentationLayer;
}

impl Model for FilledIslandDetailModel {
    type View = FilledIslandDetailView;
}
