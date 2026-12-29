use super::view::WarningToastCardView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct WarningToastCardModel {
    pub record: Toast,
    pub remove_handler: Callback<Identifier>,
}

impl From<&WarningToastCardView> for WarningToastCardModel {
    fn from(view: &WarningToastCardView) -> Self {
        let WarningToastCardView {
            record,
            remove_handler,
        } = view.clone();
        Self {
            record,
            remove_handler,
        }
    }
}

impl Layer for WarningToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for WarningToastCardModel {
    type View = WarningToastCardView;
}
