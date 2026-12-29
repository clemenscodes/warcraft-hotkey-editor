use super::view::DropTargetOverlayView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DropTargetOverlayModel {
    pub activity: bool,
}

impl From<&DropTargetOverlayView> for DropTargetOverlayModel {
    fn from(view: &DropTargetOverlayView) -> Self {
        let DropTargetOverlayView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for DropTargetOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for DropTargetOverlayModel {
    type View = DropTargetOverlayView;
}
