use super::state::SurfaceState;
use super::view::SurfaceButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct SurfaceButtonModel {
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub state: SurfaceState,
    pub lock_state: bool,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SurfaceButtonView> for SurfaceButtonModel {
    fn from(view: &SurfaceButtonView) -> Self {
        let SurfaceButtonView {
            icon,
            accessible_label,
            state,
            lock_state,
            popup_kind,
            expansion_state,
            press_state,
            click_handler,
        } = view.clone();
        Self {
            icon,
            accessible_label,
            state,
            lock_state,
            popup_kind,
            expansion_state,
            press_state,
            click_handler,
        }
    }
}

impl Layer for SurfaceButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SurfaceButtonModel {
    type View = SurfaceButtonView;
}
