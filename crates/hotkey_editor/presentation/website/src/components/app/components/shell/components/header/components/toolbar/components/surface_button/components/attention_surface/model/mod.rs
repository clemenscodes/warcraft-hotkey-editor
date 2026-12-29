use super::view::AttentionSurfaceView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AttentionSurfaceModel {
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&AttentionSurfaceView> for AttentionSurfaceModel {
    fn from(view: &AttentionSurfaceView) -> Self {
        let AttentionSurfaceView {
            icon,
            accessible_label,
            popup_kind,
            expansion_state,
            press_state,
            lock_state,
            click_handler,
        } = view.clone();
        Self {
            icon,
            accessible_label,
            popup_kind,
            expansion_state,
            press_state,
            lock_state,
            click_handler,
        }
    }
}

impl Layer for AttentionSurfaceModel {
    type Layer = PresentationLayer;
}

impl Model for AttentionSurfaceModel {
    type View = AttentionSurfaceView;
}
