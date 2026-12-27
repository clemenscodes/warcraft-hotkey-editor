use super::data::ARIA_LABEL;
use super::model::SearchButtonModel;
use crate::components::app::components::shell::components::icons::ICON_SEARCH;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub struct SearchButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) aria_label: &'static str,
    pub(super) aria_haspopup: Option<&'static str>,
    pub(super) expansion_state: Option<bool>,
    pub(super) onclick: EventHandler<MouseEvent>,
}

impl From<&SearchButtonModel> for SearchButtonPresentation {
    fn from(props: &SearchButtonModel) -> Self {
        let expansion_state = props.expansion_state;
        let onclick = props.onclick;
        let aria_haspopup = Some("dialog");
        Self {
            icon: ICON_SEARCH,
            aria_label: ARIA_LABEL,
            aria_haspopup,
            expansion_state,
            onclick,
        }
    }
}

impl Layer for SearchButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SearchButtonPresentation {
    type Model = SearchButtonModel;
}
