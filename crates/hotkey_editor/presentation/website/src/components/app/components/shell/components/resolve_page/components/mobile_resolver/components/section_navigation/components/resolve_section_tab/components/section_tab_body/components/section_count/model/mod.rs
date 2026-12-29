use super::view::SectionCountView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
