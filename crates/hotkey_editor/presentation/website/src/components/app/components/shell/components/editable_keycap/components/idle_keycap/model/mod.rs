use super::view::IdleKeycapView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct IdleKeycapModel {
    pub label: String,
}

impl From<&IdleKeycapView> for IdleKeycapModel {
    fn from(view: &IdleKeycapView) -> Self {
        let IdleKeycapView { label } = view.clone();
        Self { label }
    }
}

impl Layer for IdleKeycapModel {
    type Layer = PresentationLayer;
}

impl Model for IdleKeycapModel {
    type View = IdleKeycapView;
}
