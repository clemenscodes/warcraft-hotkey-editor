use dioxus::prelude::Props;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCardView;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerTrackView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for TemplatePagerTrackView {
    type Layer = PresentationLayer;
}

impl View for TemplatePagerTrackView {}
