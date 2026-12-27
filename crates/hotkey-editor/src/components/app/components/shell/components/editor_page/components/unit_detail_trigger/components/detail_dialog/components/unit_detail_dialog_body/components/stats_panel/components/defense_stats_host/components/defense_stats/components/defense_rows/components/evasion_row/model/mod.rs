use super::view::EvasionRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct EvasionRowModel {
    pub value: Evasion,
}

impl From<&EvasionRowView> for EvasionRowModel {
    fn from(view: &EvasionRowView) -> Self {
        let EvasionRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for EvasionRowModel {
    type Layer = PresentationLayer;
}

impl Model for EvasionRowModel {
    type View = EvasionRowView;
}
