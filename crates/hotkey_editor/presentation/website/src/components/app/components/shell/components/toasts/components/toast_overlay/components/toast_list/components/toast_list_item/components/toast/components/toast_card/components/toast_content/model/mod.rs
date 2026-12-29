use super::view::ToastContentView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ToastContentModel {
    pub title: String,
    pub description: Option<String>,
}

impl From<&ToastContentView> for ToastContentModel {
    fn from(view: &ToastContentView) -> Self {
        let ToastContentView { title, description } = view.clone();
        Self { title, description }
    }
}

impl Layer for ToastContentModel {
    type Layer = PresentationLayer;
}

impl Model for ToastContentModel {
    type View = ToastContentView;
}
