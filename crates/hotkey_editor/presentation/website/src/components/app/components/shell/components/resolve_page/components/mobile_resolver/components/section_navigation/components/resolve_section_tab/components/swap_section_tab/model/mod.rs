use super::view::SwapSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SwapSectionTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SwapSectionTabView> for SwapSectionTabModel {
    fn from(view: &SwapSectionTabView) -> Self {
        let SwapSectionTabView {
            label,
            count,
            activity,
            click_handler,
        } = view.clone();
        Self {
            label,
            count,
            activity,
            click_handler,
        }
    }
}

impl Layer for SwapSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for SwapSectionTabModel {
    type View = SwapSectionTabView;
}
