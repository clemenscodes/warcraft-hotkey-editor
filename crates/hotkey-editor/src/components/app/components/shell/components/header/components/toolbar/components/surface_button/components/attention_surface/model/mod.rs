use super::view::AttentionSurfaceView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AttentionSurfaceModel {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&AttentionSurfaceView> for AttentionSurfaceModel {
    fn from(view: &AttentionSurfaceView) -> Self {
        let AttentionSurfaceView {
            icon,
            aria_label,
            aria_haspopup,
            expansion_state,
            press_state,
            lock_state,
            onclick,
        } = view.clone();
        Self {
            icon,
            aria_label,
            aria_haspopup,
            expansion_state,
            press_state,
            lock_state,
            onclick,
        }
    }
}

impl Layer for AttentionSurfaceModel {
    type Layer = PresentationLayer;
}

impl Model for AttentionSurfaceModel {
    type View = AttentionSurfaceView;
}
