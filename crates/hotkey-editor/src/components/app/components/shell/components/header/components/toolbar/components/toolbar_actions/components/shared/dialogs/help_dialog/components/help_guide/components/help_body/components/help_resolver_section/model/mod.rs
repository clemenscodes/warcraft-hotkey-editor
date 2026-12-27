use super::view::HelpResolverSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpGlossaryItem;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HelpResolverSectionModel {
    pub glossary: &'static [&'static [HelpGlossaryItem]],
}

impl From<&HelpResolverSectionView> for HelpResolverSectionModel {
    fn from(view: &HelpResolverSectionView) -> Self {
        let HelpResolverSectionView { glossary } = view.clone();
        Self { glossary }
    }
}

impl Layer for HelpResolverSectionModel {
    type Layer = PresentationLayer;
}

impl Model for HelpResolverSectionModel {
    type View = HelpResolverSectionView;
}
