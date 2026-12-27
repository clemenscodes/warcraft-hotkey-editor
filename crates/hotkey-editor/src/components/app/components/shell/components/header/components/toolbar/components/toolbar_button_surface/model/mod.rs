use super::state::SurfaceState;
use super::view::ToolbarButtonSurfaceView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq, Default)]
pub struct ToolbarButtonSurfaceModel {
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

impl From<&ToolbarButtonSurfaceView> for ToolbarButtonSurfaceModel {
    fn from(view: &ToolbarButtonSurfaceView) -> Self {
        let ToolbarButtonSurfaceView {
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

impl Layer for ToolbarButtonSurfaceModel {
    type Layer = PresentationLayer;
}

impl Model for ToolbarButtonSurfaceModel {
    type View = ToolbarButtonSurfaceView;
}
