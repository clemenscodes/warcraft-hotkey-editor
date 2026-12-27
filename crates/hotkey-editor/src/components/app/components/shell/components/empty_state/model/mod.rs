use super::view::EmptyStateView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyStateModel {
    #[props(into)]
    pub message: String,
}

impl From<&EmptyStateView> for EmptyStateModel {
    fn from(view: &EmptyStateView) -> Self {
        let EmptyStateView { message } = view.clone();
        Self { message }
    }
}

impl Layer for EmptyStateModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyStateModel {
    type View = EmptyStateView;
}
