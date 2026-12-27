use super::view::ConflictMoreView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictMoreModel {
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ConflictMoreView> for ConflictMoreModel {
    fn from(view: &ConflictMoreView) -> Self {
        let ConflictMoreView { count, onclick } = view.clone();
        Self { count, onclick }
    }
}

impl Layer for ConflictMoreModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictMoreModel {
    type View = ConflictMoreView;
}
