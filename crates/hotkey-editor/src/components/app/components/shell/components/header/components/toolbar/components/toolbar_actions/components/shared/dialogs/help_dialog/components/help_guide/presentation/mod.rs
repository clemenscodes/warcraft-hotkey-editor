use super::data::{HELP_CONTENT, HelpContent};
use super::model::HelpGuideModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub(super) struct HelpGuidePresentation {
    pub(super) content: HelpContent,
}

pub(super) fn use_help_guide() -> HelpGuidePresentation {
    let content = HELP_CONTENT;
    HelpGuidePresentation { content }
}

impl Layer for HelpGuidePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for HelpGuidePresentation {
    type Model = HelpGuideModel;
}
