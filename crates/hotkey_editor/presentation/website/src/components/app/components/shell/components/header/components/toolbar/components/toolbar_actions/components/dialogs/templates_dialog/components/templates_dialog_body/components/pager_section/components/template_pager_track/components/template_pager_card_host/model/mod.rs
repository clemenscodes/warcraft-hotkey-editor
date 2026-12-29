use super::view::TemplatePagerCardHostView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::template::TemplatePreview;

#[derive(Clone, PartialEq)]
pub struct TemplatePagerCardHostModel {
    pub name: String,
    pub description: String,
    pub template: TemplatePreview,
    pub adoption_handler: EventHandler<()>,
}

impl From<&TemplatePagerCardHostView> for TemplatePagerCardHostModel {
    fn from(view: &TemplatePagerCardHostView) -> Self {
        let TemplatePagerCardHostView {
            name,
            description,
            template,
            adoption_handler,
        } = view.clone();
        Self {
            name,
            description,
            template,
            adoption_handler,
        }
    }
}

impl Layer for TemplatePagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatePagerCardHostModel {
    type View = TemplatePagerCardHostView;
}
