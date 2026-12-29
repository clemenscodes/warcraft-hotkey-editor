use super::view::HelpBodyView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpContent;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpBodyModel {
    pub content: HelpContent,
}

impl From<&HelpBodyView> for HelpBodyModel {
    fn from(view: &HelpBodyView) -> Self {
        let HelpBodyView { content } = view.clone();
        Self { content }
    }
}

impl Layer for HelpBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HelpBodyModel {
    type View = HelpBodyView;
}
