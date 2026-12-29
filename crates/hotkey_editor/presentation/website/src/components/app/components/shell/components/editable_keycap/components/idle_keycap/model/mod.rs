use super::view::IdleKeycapView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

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
