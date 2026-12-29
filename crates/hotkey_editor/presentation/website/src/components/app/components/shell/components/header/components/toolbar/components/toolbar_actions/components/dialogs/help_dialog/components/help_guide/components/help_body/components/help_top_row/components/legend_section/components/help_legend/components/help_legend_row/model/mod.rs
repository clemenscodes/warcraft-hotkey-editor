use super::view::HelpLegendRowView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpLegendEntry;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpLegendRowModel {
    pub entry: HelpLegendEntry,
}

impl From<&HelpLegendRowView> for HelpLegendRowModel {
    fn from(view: &HelpLegendRowView) -> Self {
        let HelpLegendRowView { entry } = view.clone();
        Self { entry }
    }
}

impl Layer for HelpLegendRowModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendRowModel {
    type View = HelpLegendRowView;
}
