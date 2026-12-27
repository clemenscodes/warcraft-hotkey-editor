use super::super::super::presentation::FollowerPresentation;
use super::view::CommandFollowerGhostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CommandFollowerGhostModel {
    pub presentation: FollowerPresentation,
}

impl From<&CommandFollowerGhostView> for CommandFollowerGhostModel {
    fn from(view: &CommandFollowerGhostView) -> Self {
        let CommandFollowerGhostView { presentation } = view.clone();
        Self { presentation }
    }
}

impl Layer for CommandFollowerGhostModel {
    type Layer = PresentationLayer;
}

impl Model for CommandFollowerGhostModel {
    type View = CommandFollowerGhostView;
}
