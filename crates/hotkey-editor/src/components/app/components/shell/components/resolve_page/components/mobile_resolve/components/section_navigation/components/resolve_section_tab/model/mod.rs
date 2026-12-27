use super::view::ResolveSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveSectionTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ResolveSectionTabView> for ResolveSectionTabModel {
    fn from(view: &ResolveSectionTabView) -> Self {
        let ResolveSectionTabView {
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

impl Layer for ResolveSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionTabModel {
    type View = ResolveSectionTabView;
}
