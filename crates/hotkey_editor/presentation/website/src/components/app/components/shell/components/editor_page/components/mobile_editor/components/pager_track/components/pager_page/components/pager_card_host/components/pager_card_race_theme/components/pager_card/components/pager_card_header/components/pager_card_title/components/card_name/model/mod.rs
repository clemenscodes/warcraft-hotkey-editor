use super::view::CardNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CardNameModel {
    pub name: String,
}

impl From<&CardNameView> for CardNameModel {
    fn from(view: &CardNameView) -> Self {
        let CardNameView { name } = view.clone();
        Self { name }
    }
}

impl Layer for CardNameModel {
    type Layer = PresentationLayer;
}

impl Model for CardNameModel {
    type View = CardNameView;
}
