use super::view::SwapSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SwapSectionTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SwapSectionTabView> for SwapSectionTabModel {
    fn from(view: &SwapSectionTabView) -> Self {
        let SwapSectionTabView {
            label,
            count,
            active,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            active,
            onclick,
        }
    }
}

impl Layer for SwapSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for SwapSectionTabModel {
    type View = SwapSectionTabView;
}
