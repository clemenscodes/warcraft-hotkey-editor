use super::view::ResolvePagerView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolvePagerModel {
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl From<&ResolvePagerView> for ResolvePagerModel {
    fn from(view: &ResolvePagerView) -> Self {
        let ResolvePagerView { section, obstacles } = view.clone();
        Self { section, obstacles }
    }
}

impl Layer for ResolvePagerModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePagerModel {
    type View = ResolvePagerView;
}
