use super::view::BrandTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BrandTitleModel {
    pub title: &'static str,
}

impl From<&BrandTitleView> for BrandTitleModel {
    fn from(view: &BrandTitleView) -> Self {
        let BrandTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for BrandTitleModel {
    type Layer = PresentationLayer;
}

impl Model for BrandTitleModel {
    type View = BrandTitleView;
}
