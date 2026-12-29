use super::view::DropTargetRingView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DropTargetRingModel {
    pub activity: bool,
}

impl From<&DropTargetRingView> for DropTargetRingModel {
    fn from(view: &DropTargetRingView) -> Self {
        let DropTargetRingView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for DropTargetRingModel {
    type Layer = PresentationLayer;
}

impl Model for DropTargetRingModel {
    type View = DropTargetRingView;
}
