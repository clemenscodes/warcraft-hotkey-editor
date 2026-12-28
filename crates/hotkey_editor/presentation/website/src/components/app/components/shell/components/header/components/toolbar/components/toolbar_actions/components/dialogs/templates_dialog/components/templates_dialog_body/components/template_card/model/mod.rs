use super::view::TemplateCardView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::template::TemplatePreview;

#[derive(Clone, PartialEq)]
pub struct TemplateCardModel {
    pub name: String,
    pub description: String,
    pub template: TemplatePreview,
    pub adoption_handler: EventHandler<()>,
}

impl From<&TemplateCardView> for TemplateCardModel {
    fn from(view: &TemplateCardView) -> Self {
        let TemplateCardView {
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

impl Layer for TemplateCardModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateCardModel {
    type View = TemplateCardView;
}
