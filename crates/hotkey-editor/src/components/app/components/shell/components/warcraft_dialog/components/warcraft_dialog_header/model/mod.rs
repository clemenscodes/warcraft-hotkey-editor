use super::view::WarcraftDialogHeaderView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WarcraftDialogHeaderModel {
    #[props(into)]
    pub title: String,
    pub on_close: Callback<()>,
}

impl From<&WarcraftDialogHeaderView> for WarcraftDialogHeaderModel {
    fn from(view: &WarcraftDialogHeaderView) -> Self {
        let WarcraftDialogHeaderView { title, on_close } = view.clone();
        Self { title, on_close }
    }
}

impl Layer for WarcraftDialogHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for WarcraftDialogHeaderModel {
    type View = WarcraftDialogHeaderView;
}
