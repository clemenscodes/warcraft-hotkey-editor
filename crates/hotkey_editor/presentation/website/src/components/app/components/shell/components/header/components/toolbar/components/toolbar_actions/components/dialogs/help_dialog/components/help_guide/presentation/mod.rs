use super::data::{HELP_CONTENT, HelpContent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;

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
