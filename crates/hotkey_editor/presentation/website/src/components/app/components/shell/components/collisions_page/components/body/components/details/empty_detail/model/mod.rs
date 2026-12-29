use super::view::EmptyDetailView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct EmptyDetailModel {
    pub prompt: String,
}

impl From<&EmptyDetailView> for EmptyDetailModel {
    fn from(view: &EmptyDetailView) -> Self {
        let EmptyDetailView { prompt } = view.clone();
        Self { prompt }
    }
}

impl Layer for EmptyDetailModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyDetailModel {
    type View = EmptyDetailView;
}
