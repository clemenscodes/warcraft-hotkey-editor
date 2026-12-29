use super::view::NoticeTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NoticeTextModel {
    pub description: Option<String>,
}

impl From<&NoticeTextView> for NoticeTextModel {
    fn from(view: &NoticeTextView) -> Self {
        let NoticeTextView { description } = view.clone();
        Self { description }
    }
}

impl Layer for NoticeTextModel {
    type Layer = PresentationLayer;
}

impl Model for NoticeTextModel {
    type View = NoticeTextView;
}
