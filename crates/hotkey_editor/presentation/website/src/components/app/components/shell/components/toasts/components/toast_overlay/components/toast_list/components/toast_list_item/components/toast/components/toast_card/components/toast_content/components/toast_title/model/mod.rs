use super::view::ToastTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ToastTitleModel {
    pub title: String,
}

impl From<&ToastTitleView> for ToastTitleModel {
    fn from(view: &ToastTitleView) -> Self {
        let ToastTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for ToastTitleModel {
    type Layer = PresentationLayer;
}

impl Model for ToastTitleModel {
    type View = ToastTitleView;
}
