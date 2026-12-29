use super::view::InformationToastCardView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct InformationToastCardModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&InformationToastCardView> for InformationToastCardModel {
    fn from(view: &InformationToastCardView) -> Self {
        let InformationToastCardView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for InformationToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for InformationToastCardModel {
    type View = InformationToastCardView;
}
