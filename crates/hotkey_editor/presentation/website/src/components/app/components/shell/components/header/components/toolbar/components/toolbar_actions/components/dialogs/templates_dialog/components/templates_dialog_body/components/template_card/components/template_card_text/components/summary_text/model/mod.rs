use super::view::SummaryTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SummaryTextModel {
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
