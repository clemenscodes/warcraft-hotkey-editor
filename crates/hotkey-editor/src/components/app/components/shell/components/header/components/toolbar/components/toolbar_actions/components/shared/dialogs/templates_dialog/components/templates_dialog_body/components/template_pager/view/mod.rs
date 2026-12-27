use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::templates_dialog::components::templates_dialog_body::components::shared::template_card::TemplateCardView;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct TemplatePagerView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for TemplatePagerView {
    type Layer = PresentationLayer;
}

impl View for TemplatePagerView {}
