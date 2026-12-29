use super::view::InformationWarningView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationWarningModel {
    pub caution: Option<&'static str>,
}

impl From<&InformationWarningView> for InformationWarningModel {
    fn from(view: &InformationWarningView) -> Self {
        let InformationWarningView { caution } = view.clone();
        Self { caution }
    }
}

impl Layer for InformationWarningModel {
    type Layer = PresentationLayer;
}

impl Model for InformationWarningModel {
    type View = InformationWarningView;
}
