use super::view::MovePanelView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MovePanelModel {
    pub move_view: MoveView,
}

impl From<&MovePanelView> for MovePanelModel {
    fn from(view: &MovePanelView) -> Self {
        let MovePanelView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MovePanelModel {
    type Layer = PresentationLayer;
}

impl Model for MovePanelModel {
    type View = MovePanelView;
}
