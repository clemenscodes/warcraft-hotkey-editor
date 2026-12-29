use super::view::ChevronIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ChevronIconModel {
    pub open_state: bool,
}

impl From<&ChevronIconView> for ChevronIconModel {
    fn from(view: &ChevronIconView) -> Self {
        let ChevronIconView { open_state } = view.clone();
        Self { open_state }
    }
}

impl Layer for ChevronIconModel {
    type Layer = PresentationLayer;
}

impl Model for ChevronIconModel {
    type View = ChevronIconView;
}
