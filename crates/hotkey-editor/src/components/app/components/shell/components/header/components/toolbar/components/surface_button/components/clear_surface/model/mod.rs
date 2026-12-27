use super::view::ClearSurfaceView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClearSurfaceModel {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ClearSurfaceView> for ClearSurfaceModel {
    fn from(view: &ClearSurfaceView) -> Self {
        let ClearSurfaceView {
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

impl Layer for ClearSurfaceModel {
    type Layer = PresentationLayer;
}

impl Model for ClearSurfaceModel {
    type View = ClearSurfaceView;
}
