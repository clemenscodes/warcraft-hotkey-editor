use super::view::EmptyUnitDetailView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyUnitDetailModel {
    #[props(into)]
    pub message: String,
}

impl From<&EmptyUnitDetailView> for EmptyUnitDetailModel {
    fn from(view: &EmptyUnitDetailView) -> Self {
        let EmptyUnitDetailView { message } = view.clone();
        Self { message }
    }
}

impl Layer for EmptyUnitDetailModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyUnitDetailModel {
    type View = EmptyUnitDetailView;
}
