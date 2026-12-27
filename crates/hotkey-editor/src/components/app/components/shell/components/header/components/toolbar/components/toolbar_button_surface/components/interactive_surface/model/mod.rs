use super::view::InteractiveSurfaceView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InteractiveSurfaceModel {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&InteractiveSurfaceView> for InteractiveSurfaceModel {
    fn from(view: &InteractiveSurfaceView) -> Self {
        let InteractiveSurfaceView {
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

impl Layer for InteractiveSurfaceModel {
    type Layer = PresentationLayer;
}

impl Model for InteractiveSurfaceModel {
    type View = InteractiveSurfaceView;
}
