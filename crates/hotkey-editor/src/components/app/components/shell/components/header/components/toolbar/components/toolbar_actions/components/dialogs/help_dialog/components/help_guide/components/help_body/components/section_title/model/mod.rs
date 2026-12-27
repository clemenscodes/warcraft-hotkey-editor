use super::view::SectionTitleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SectionTitleModel {
    #[props(into)]
    pub title: String,
}

impl From<&SectionTitleView> for SectionTitleModel {
    fn from(view: &SectionTitleView) -> Self {
        let SectionTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for SectionTitleModel {
    type Layer = PresentationLayer;
}

impl Model for SectionTitleModel {
    type View = SectionTitleView;
}
