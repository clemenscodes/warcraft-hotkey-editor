use super::view::ActiveAccentView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveAccentModel {
    pub concealment: bool,
}

impl From<&ActiveAccentView> for ActiveAccentModel {
    fn from(view: &ActiveAccentView) -> Self {
        let ActiveAccentView { concealment } = *view;
        Self { concealment }
    }
}

impl Layer for ActiveAccentModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveAccentModel {
    type View = ActiveAccentView;
}
