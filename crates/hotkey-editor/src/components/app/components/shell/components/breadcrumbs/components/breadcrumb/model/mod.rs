use super::view::BreadcrumbView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&BreadcrumbView> for BreadcrumbModel {
    fn from(view: &BreadcrumbView) -> Self {
        let BreadcrumbView {
            label,
            count,
            active,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            active,
            onclick,
        }
    }
}

impl Layer for BreadcrumbModel {
    type Layer = PresentationLayer;
}

impl Model for BreadcrumbModel {
    type View = BreadcrumbView;
}
