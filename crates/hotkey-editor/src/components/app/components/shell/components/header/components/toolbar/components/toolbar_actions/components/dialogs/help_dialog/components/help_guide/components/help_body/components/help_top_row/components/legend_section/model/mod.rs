use super::view::LegendSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpLegendEntry;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct LegendSectionModel {
    pub rows: &'static [HelpLegendEntry],
}

impl From<&LegendSectionView> for LegendSectionModel {
    fn from(view: &LegendSectionView) -> Self {
        let LegendSectionView { rows } = view.clone();
        Self { rows }
    }
}

impl Layer for LegendSectionModel {
    type Layer = PresentationLayer;
}

impl Model for LegendSectionModel {
    type View = LegendSectionView;
}
