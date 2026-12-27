use super::view::ChevronIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ChevronIconModel {
    pub is_open: bool,
}

impl From<&ChevronIconView> for ChevronIconModel {
    fn from(view: &ChevronIconView) -> Self {
        let ChevronIconView { is_open } = view.clone();
        Self { is_open }
    }
}

impl Layer for ChevronIconModel {
    type Layer = PresentationLayer;
}

impl Model for ChevronIconModel {
    type View = ChevronIconView;
}
