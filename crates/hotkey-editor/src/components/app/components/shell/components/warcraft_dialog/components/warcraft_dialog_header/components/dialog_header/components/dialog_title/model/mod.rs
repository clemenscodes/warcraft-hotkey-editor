use super::view::DialogTitleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogTitleModel {
    #[props(into)]
    pub title: String,
}

impl From<&DialogTitleView> for DialogTitleModel {
    fn from(view: &DialogTitleView) -> Self {
        let DialogTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for DialogTitleModel {
    type Layer = PresentationLayer;
}

impl Model for DialogTitleModel {
    type View = DialogTitleView;
}
