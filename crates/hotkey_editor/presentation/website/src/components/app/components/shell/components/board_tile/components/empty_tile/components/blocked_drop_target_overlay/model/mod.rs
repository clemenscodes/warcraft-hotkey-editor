use super::view::BlockedDropTargetOverlayView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct BlockedDropTargetOverlayModel {
    pub activity: bool,
}

impl From<&BlockedDropTargetOverlayView> for BlockedDropTargetOverlayModel {
    fn from(view: &BlockedDropTargetOverlayView) -> Self {
        let BlockedDropTargetOverlayView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for BlockedDropTargetOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for BlockedDropTargetOverlayModel {
    type View = BlockedDropTargetOverlayView;
}
