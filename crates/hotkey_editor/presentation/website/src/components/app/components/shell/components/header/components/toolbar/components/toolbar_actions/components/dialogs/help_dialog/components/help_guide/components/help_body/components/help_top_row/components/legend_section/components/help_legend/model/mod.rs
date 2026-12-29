use super::view::HelpLegendView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpLegendEntry;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpLegendModel {
    pub rows: &'static [HelpLegendEntry],
}

impl From<&HelpLegendView> for HelpLegendModel {
    fn from(view: &HelpLegendView) -> Self {
        let HelpLegendView { rows } = view.clone();
        Self { rows }
    }
}

impl Layer for HelpLegendModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendModel {
    type View = HelpLegendView;
}
