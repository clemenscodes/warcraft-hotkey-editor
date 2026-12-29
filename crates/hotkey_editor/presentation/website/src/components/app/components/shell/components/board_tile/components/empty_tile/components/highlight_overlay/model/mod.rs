use super::view::HighlightOverlayView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HighlightOverlayModel {
    pub activity: bool,
}

impl From<&HighlightOverlayView> for HighlightOverlayModel {
    fn from(view: &HighlightOverlayView) -> Self {
        let HighlightOverlayView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for HighlightOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for HighlightOverlayModel {
    type View = HighlightOverlayView;
}
