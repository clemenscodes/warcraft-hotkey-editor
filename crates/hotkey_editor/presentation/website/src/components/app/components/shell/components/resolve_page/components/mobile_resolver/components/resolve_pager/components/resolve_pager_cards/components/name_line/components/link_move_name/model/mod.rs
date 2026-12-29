use super::view::LinkMoveNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LinkMoveNameModel {
    pub text: String,
}

impl From<&LinkMoveNameView> for LinkMoveNameModel {
    fn from(view: &LinkMoveNameView) -> Self {
        let LinkMoveNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for LinkMoveNameModel {
    type Layer = PresentationLayer;
}

impl Model for LinkMoveNameModel {
    type View = LinkMoveNameView;
}
