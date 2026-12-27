use super::view::CommandFillView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CommandFillModel {
    pub active: bool,
}

impl From<&CommandFillView> for CommandFillModel {
    fn from(view: &CommandFillView) -> Self {
        let CommandFillView { active } = view.clone();
        Self { active }
    }
}

impl Layer for CommandFillModel {
    type Layer = PresentationLayer;
}

impl Model for CommandFillModel {
    type View = CommandFillView;
}
