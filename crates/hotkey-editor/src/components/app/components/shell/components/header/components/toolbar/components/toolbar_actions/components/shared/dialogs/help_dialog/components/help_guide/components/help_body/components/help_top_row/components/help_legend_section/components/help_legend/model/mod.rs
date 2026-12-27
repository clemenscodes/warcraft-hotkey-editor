use super::view::HelpLegendView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpLegendEntry;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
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
