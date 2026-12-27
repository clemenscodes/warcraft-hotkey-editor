use super::view::ItemLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ItemLabelModel {
    pub text: String,
}

impl From<&ItemLabelView> for ItemLabelModel {
    fn from(view: &ItemLabelView) -> Self {
        let ItemLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ItemLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ItemLabelModel {
    type View = ItemLabelView;
}
