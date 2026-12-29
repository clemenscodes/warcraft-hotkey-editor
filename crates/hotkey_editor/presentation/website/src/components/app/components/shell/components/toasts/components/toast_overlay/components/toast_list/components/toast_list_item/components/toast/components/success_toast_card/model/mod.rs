use super::view::SuccessToastCardView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct SuccessToastCardModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&SuccessToastCardView> for SuccessToastCardModel {
    fn from(view: &SuccessToastCardView) -> Self {
        let SuccessToastCardView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for SuccessToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for SuccessToastCardModel {
    type View = SuccessToastCardView;
}
