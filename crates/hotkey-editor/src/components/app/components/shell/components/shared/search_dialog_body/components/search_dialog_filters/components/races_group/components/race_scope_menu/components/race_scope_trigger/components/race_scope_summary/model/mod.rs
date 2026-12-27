use super::view::RaceScopeSummaryView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopeSummaryModel {
    #[props(into)]
    pub summary: String,
}

impl From<&RaceScopeSummaryView> for RaceScopeSummaryModel {
    fn from(view: &RaceScopeSummaryView) -> Self {
        let RaceScopeSummaryView { summary } = view.clone();
        Self { summary }
    }
}

impl Layer for RaceScopeSummaryModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopeSummaryModel {
    type View = RaceScopeSummaryView;
}
