use super::view::ScopeSummaryView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ScopeSummaryModel {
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
