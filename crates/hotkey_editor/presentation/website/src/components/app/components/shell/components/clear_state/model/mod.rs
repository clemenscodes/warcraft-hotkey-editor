use super::view::ClearStateView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ClearStateModel {
    pub text: &'static str,
}

impl From<&ClearStateView> for ClearStateModel {
    fn from(view: &ClearStateView) -> Self {
        let ClearStateView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ClearStateModel {
    type Layer = PresentationLayer;
}

impl Model for ClearStateModel {
    type View = ClearStateView;
}
