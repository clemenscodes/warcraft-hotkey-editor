use super::view::HelpLegendSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpLegendEntry;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpLegendSectionModel {
    pub rows: &'static [HelpLegendEntry],
}

impl From<&HelpLegendSectionView> for HelpLegendSectionModel {
    fn from(view: &HelpLegendSectionView) -> Self {
        let HelpLegendSectionView { rows } = view.clone();
        Self { rows }
    }
}

impl Layer for HelpLegendSectionModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendSectionModel {
    type View = HelpLegendSectionView;
}
