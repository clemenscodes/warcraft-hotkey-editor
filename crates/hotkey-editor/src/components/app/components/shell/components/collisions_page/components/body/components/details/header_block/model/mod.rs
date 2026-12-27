use super::view::HeaderBlockView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeaderBlockModel {
    pub unit: UnitIconView,
    pub count: usize,
}

impl From<&HeaderBlockView> for HeaderBlockModel {
    fn from(view: &HeaderBlockView) -> Self {
        let HeaderBlockView { unit, count } = view.clone();
        Self { unit, count }
    }
}

impl Layer for HeaderBlockModel {
    type Layer = PresentationLayer;
}

impl Model for HeaderBlockModel {
    type View = HeaderBlockView;
}
