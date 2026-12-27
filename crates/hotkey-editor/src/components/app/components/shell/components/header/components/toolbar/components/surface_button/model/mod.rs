use super::state::SurfaceState;
use super::view::SurfaceButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq, Default)]
pub struct SurfaceButtonModel {
    pub icon: &'static str,
    pub aria_label: &'static str,
    #[props(default)]
    pub state: SurfaceState,
    #[props(default)]
    pub lock_state: bool,
    #[props(default)]
    pub aria_haspopup: Option<&'static str>,
    #[props(default)]
    pub expansion_state: Option<bool>,
    #[props(default)]
    pub press_state: Option<bool>,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SurfaceButtonView> for SurfaceButtonModel {
    fn from(view: &SurfaceButtonView) -> Self {
        let SurfaceButtonView {
            icon,
            aria_label,
            state,
            lock_state,
            aria_haspopup,
            expansion_state,
            press_state,
            onclick,
        } = view.clone();
        Self {
            icon,
            aria_label,
            state,
            lock_state,
            aria_haspopup,
            expansion_state,
            press_state,
            onclick,
        }
    }
}

impl Layer for SurfaceButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SurfaceButtonModel {
    type View = SurfaceButtonView;
}
