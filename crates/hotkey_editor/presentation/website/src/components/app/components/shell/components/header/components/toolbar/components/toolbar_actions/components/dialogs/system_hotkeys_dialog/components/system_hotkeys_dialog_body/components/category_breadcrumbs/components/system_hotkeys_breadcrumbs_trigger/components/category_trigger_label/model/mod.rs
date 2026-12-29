use super::view::CategoryTriggerLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CategoryTriggerLabelModel {
    pub text: String,
}

impl From<&CategoryTriggerLabelView> for CategoryTriggerLabelModel {
    fn from(view: &CategoryTriggerLabelView) -> Self {
        let CategoryTriggerLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CategoryTriggerLabelModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryTriggerLabelModel {
    type View = CategoryTriggerLabelView;
}
