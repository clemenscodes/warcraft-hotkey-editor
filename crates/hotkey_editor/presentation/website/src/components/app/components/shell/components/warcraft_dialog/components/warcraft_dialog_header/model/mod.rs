use super::view::WarcraftDialogHeaderView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct WarcraftDialogHeaderModel {
    pub title: String,
    pub close_handler: Callback<()>,
}

impl From<&WarcraftDialogHeaderView> for WarcraftDialogHeaderModel {
    fn from(view: &WarcraftDialogHeaderView) -> Self {
        let WarcraftDialogHeaderView {
            title,
            close_handler,
        } = view.clone();
        Self {
            title,
            close_handler,
        }
    }
}

impl Layer for WarcraftDialogHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for WarcraftDialogHeaderModel {
    type View = WarcraftDialogHeaderView;
}
