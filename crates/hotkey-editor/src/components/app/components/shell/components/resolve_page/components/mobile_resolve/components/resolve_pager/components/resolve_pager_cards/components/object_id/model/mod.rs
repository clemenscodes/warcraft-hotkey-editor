use super::view::ObjectIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ObjectIdModel {
    #[props(into)]
    pub text: String,
}

impl From<&ObjectIdView> for ObjectIdModel {
    fn from(view: &ObjectIdView) -> Self {
        let ObjectIdView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ObjectIdModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdModel {
    type View = ObjectIdView;
}
