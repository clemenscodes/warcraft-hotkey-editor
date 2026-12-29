use super::view::IslandPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IslandPagerCardHostModel {
    pub island: IslandView,
}

impl From<&IslandPagerCardHostView> for IslandPagerCardHostModel {
    fn from(view: &IslandPagerCardHostView) -> Self {
        let IslandPagerCardHostView { island } = view.clone();
        Self { island }
    }
}

impl Layer for IslandPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for IslandPagerCardHostModel {
    type View = IslandPagerCardHostView;
}
