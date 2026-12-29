use super::view::EmptyUnitDetailView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct EmptyUnitDetailModel {
    pub message: String,
}

impl From<&EmptyUnitDetailView> for EmptyUnitDetailModel {
    fn from(view: &EmptyUnitDetailView) -> Self {
        let EmptyUnitDetailView { message } = view.clone();
        Self { message }
    }
}

impl Layer for EmptyUnitDetailModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyUnitDetailModel {
    type View = EmptyUnitDetailView;
}
