use super::view::ResolverSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::data::HelpGlossaryItem;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct ResolverSectionModel {
    pub glossary: &'static [&'static [HelpGlossaryItem]],
}

impl From<&ResolverSectionView> for ResolverSectionModel {
    fn from(view: &ResolverSectionView) -> Self {
        let ResolverSectionView { glossary } = view.clone();
        Self { glossary }
    }
}

impl Layer for ResolverSectionModel {
    type Layer = PresentationLayer;
}

impl Model for ResolverSectionModel {
    type View = ResolverSectionView;
}
