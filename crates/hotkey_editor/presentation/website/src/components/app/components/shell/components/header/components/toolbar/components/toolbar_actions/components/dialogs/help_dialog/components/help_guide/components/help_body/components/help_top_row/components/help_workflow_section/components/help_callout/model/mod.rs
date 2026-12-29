use super::view::HelpCalloutView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpSegment;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpCalloutModel {
    pub steps: &'static [&'static [HelpSegment]],
}

impl From<&HelpCalloutView> for HelpCalloutModel {
    fn from(view: &HelpCalloutView) -> Self {
        let HelpCalloutView { steps } = view.clone();
        Self { steps }
    }
}

impl Layer for HelpCalloutModel {
    type Layer = PresentationLayer;
}

impl Model for HelpCalloutModel {
    type View = HelpCalloutView;
}
