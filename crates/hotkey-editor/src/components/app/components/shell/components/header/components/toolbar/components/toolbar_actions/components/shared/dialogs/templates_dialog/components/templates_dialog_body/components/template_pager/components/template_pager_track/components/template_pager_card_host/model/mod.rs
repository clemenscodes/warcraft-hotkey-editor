use super::view::TemplatePagerCardHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::ResolvedTemplate;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerCardHostModel {
    pub name: String,
    pub description: String,
    pub resolved: ResolvedTemplate,
    pub on_apply: EventHandler<()>,
}

impl From<&TemplatePagerCardHostView> for TemplatePagerCardHostModel {
    fn from(view: &TemplatePagerCardHostView) -> Self {
        let TemplatePagerCardHostView {
            name,
            description,
            resolved,
            on_apply,
        } = view.clone();
        Self {
            name,
            description,
            resolved,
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
