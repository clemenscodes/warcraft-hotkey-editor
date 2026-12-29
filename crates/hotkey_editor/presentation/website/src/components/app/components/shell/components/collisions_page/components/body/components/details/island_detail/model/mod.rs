use super::view::IslandDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IslandDetailModel {
    pub islands: Vec<IslandView>,
}

impl From<&IslandDetailView> for IslandDetailModel {
    fn from(view: &IslandDetailView) -> Self {
        let IslandDetailView { islands } = view.clone();
        Self { islands }
    }
}

impl Layer for IslandDetailModel {
    type Layer = PresentationLayer;
}

impl Model for IslandDetailModel {
    type View = IslandDetailView;
}
