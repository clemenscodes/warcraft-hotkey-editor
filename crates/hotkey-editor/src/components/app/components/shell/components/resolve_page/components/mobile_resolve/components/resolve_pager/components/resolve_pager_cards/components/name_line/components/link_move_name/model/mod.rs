use super::view::LinkMoveNameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LinkMoveNameModel {
    #[props(into)]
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
