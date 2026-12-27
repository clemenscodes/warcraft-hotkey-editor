use super::view::MovePagerCardHostView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MovePagerCardHostModel {
    pub move_view: MoveView,
}

impl From<&MovePagerCardHostView> for MovePagerCardHostModel {
    fn from(view: &MovePagerCardHostView) -> Self {
        let MovePagerCardHostView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MovePagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for MovePagerCardHostModel {
    type View = MovePagerCardHostView;
}
