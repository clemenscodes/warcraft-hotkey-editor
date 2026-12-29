use super::data::ACCESSIBLE_LABEL;
use super::model::SearchButtonModel;
use crate::components::app::components::shell::components::icons::ICON_SEARCH;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub struct SearchButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) popup_kind: Option<&'static str>,
    pub(super) expansion_state: Option<bool>,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl From<&SearchButtonModel> for SearchButtonPresentation {
    fn from(props: &SearchButtonModel) -> Self {
        let expansion_state = props.expansion_state;
        let click_handler = props.click_handler;
        let popup_kind = Some("dialog");
        Self {
            icon: ICON_SEARCH,
            accessible_label: ACCESSIBLE_LABEL,
            popup_kind,
            expansion_state,
            click_handler,
        }
    }
}

impl Layer for SearchButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SearchButtonPresentation {
    type Model = SearchButtonModel;
}
