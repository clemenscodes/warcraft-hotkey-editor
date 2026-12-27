use super::view::SummaryTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SummaryTextModel {
    #[props(into)]
    pub description: String,
}

impl From<&SummaryTextView> for SummaryTextModel {
    fn from(view: &SummaryTextView) -> Self {
        let SummaryTextView { description } = view.clone();
        Self { description }
    }
}

impl Layer for SummaryTextModel {
    type Layer = PresentationLayer;
}

impl Model for SummaryTextModel {
    type View = SummaryTextView;
}
