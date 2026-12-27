use super::view::ScopeSummaryView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ScopeSummaryModel {
    #[props(into)]
    pub summary: String,
}

impl From<&ScopeSummaryView> for ScopeSummaryModel {
    fn from(view: &ScopeSummaryView) -> Self {
        let ScopeSummaryView { summary } = view.clone();
        Self { summary }
    }
}

impl Layer for ScopeSummaryModel {
    type Layer = PresentationLayer;
}

impl Model for ScopeSummaryModel {
    type View = ScopeSummaryView;
}
