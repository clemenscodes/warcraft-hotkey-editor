use super::view::TemplatePagerCardHostView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::template::TemplatePreview;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerCardHostModel {
    pub name: String,
    pub description: String,
    pub template: TemplatePreview,
    pub on_apply: EventHandler<()>,
}

impl From<&TemplatePagerCardHostView> for TemplatePagerCardHostModel {
    fn from(view: &TemplatePagerCardHostView) -> Self {
        let TemplatePagerCardHostView {
            name,
            description,
            template,
            on_apply,
        } = view.clone();
        Self {
            name,
            description,
            template,
            on_apply,
        }
    }
}

impl Layer for TemplatePagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatePagerCardHostModel {
    type View = TemplatePagerCardHostView;
}
