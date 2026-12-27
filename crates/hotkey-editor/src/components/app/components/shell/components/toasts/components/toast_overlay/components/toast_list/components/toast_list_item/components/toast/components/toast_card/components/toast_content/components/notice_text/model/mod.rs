use super::view::NoticeTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
