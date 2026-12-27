use super::view::ActiveBreadcrumbView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveBreadcrumbModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ActiveBreadcrumbView> for ActiveBreadcrumbModel {
    fn from(view: &ActiveBreadcrumbView) -> Self {
        let ActiveBreadcrumbView {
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

impl Layer for ActiveBreadcrumbModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveBreadcrumbModel {
    type View = ActiveBreadcrumbView;
}
