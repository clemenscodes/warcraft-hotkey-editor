use super::view::SectionCountView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SectionCountModel {
    pub count: usize,
}

impl From<&SectionCountView> for SectionCountModel {
    fn from(view: &SectionCountView) -> Self {
        let SectionCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for SectionCountModel {
    type Layer = PresentationLayer;
}

impl Model for SectionCountModel {
    type View = SectionCountView;
}
