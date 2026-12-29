use super::view::ItemLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
