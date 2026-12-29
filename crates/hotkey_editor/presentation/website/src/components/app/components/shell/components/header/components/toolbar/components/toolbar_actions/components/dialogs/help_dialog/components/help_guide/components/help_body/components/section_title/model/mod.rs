use super::view::SectionTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SectionTitleModel {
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
