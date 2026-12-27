use super::view::HelpTopRowView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpContent;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpTopRowModel {
    pub content: HelpContent,
}

impl From<&HelpTopRowView> for HelpTopRowModel {
    fn from(view: &HelpTopRowView) -> Self {
        let HelpTopRowView { content } = view.clone();
        Self { content }
    }
}

impl Layer for HelpTopRowModel {
    type Layer = PresentationLayer;
}

impl Model for HelpTopRowModel {
    type View = HelpTopRowView;
}
