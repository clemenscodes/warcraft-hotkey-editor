use super::view::HelpWorkflowSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpSegment;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpWorkflowSectionModel {
    pub steps: &'static [&'static [HelpSegment]],
}

impl From<&HelpWorkflowSectionView> for HelpWorkflowSectionModel {
    fn from(view: &HelpWorkflowSectionView) -> Self {
        let HelpWorkflowSectionView { steps } = view.clone();
        Self { steps }
    }
}

impl Layer for HelpWorkflowSectionModel {
    type Layer = PresentationLayer;
}

impl Model for HelpWorkflowSectionModel {
    type View = HelpWorkflowSectionView;
}
