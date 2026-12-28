use super::view::CommandFillView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct CommandFillModel {
    pub activity: bool,
}

impl From<&CommandFillView> for CommandFillModel {
    fn from(view: &CommandFillView) -> Self {
        let CommandFillView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for CommandFillModel {
    type Layer = PresentationLayer;
}

impl Model for CommandFillModel {
    type View = CommandFillView;
}
