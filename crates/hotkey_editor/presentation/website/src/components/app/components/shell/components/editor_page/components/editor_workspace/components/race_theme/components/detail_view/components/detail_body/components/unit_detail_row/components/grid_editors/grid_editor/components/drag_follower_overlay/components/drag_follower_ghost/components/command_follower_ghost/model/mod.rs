use super::super::super::presentation::FollowerPresentation;
use super::view::CommandFollowerGhostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
