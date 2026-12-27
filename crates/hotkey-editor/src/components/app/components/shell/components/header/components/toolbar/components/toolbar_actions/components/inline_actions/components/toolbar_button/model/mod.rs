use super::view::ToolbarButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq, Default)]
pub struct ToolbarButtonModel {
    pub icon: &'static str,
    pub aria_label: &'static str,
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

impl From<&ToolbarButtonView> for ToolbarButtonModel {
    fn from(view: &ToolbarButtonView) -> Self {
        let ToolbarButtonView {
            icon,
            aria_label,
            lock_state,
            aria_haspopup,
            expansion_state,
            press_state,
            onclick,
        } = view.clone();
        Self {
            icon,
            aria_label,
            lock_state,
            aria_haspopup,
            expansion_state,
            press_state,
            onclick,
        }
    }
}

impl Layer for ToolbarButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ToolbarButtonModel {
    type View = ToolbarButtonView;
}
