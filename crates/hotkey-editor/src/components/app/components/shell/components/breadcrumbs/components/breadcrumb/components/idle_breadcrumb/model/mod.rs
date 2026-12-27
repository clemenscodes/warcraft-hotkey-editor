use super::view::IdleBreadcrumbView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleBreadcrumbModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&IdleBreadcrumbView> for IdleBreadcrumbModel {
    fn from(view: &IdleBreadcrumbView) -> Self {
        let IdleBreadcrumbView {
            label,
            count,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            onclick,
        }
    }
}

impl Layer for IdleBreadcrumbModel {
    type Layer = PresentationLayer;
}

impl Model for IdleBreadcrumbModel {
    type View = IdleBreadcrumbView;
}
