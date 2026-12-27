use super::view::HighlightOverlayView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HighlightOverlayModel {
    pub active: bool,
}

impl From<&HighlightOverlayView> for HighlightOverlayModel {
    fn from(view: &HighlightOverlayView) -> Self {
        let HighlightOverlayView { active } = view.clone();
        Self { active }
    }
}

impl Layer for HighlightOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for HighlightOverlayModel {
    type View = HighlightOverlayView;
}
