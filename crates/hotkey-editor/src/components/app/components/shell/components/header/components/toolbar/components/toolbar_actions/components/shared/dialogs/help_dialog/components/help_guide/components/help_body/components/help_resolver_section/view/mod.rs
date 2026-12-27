use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::help_dialog::components::help_guide::data::HelpGlossaryItem;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HelpResolverSectionView {
    pub glossary: &'static [&'static [HelpGlossaryItem]],
}

impl Layer for HelpResolverSectionView {
    type Layer = PresentationLayer;
}

impl View for HelpResolverSectionView {}
