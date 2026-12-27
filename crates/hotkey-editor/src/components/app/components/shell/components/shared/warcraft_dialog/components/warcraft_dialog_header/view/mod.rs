use super::WarcraftDialogHeader;
use super::model::WarcraftDialogHeaderModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct WarcraftDialogHeaderView {
    pub title: String,
    pub on_close: Callback<()>,
}

impl Layer for WarcraftDialogHeaderView {
    type Layer = PresentationLayer;
}

impl View for WarcraftDialogHeaderView {}

impl Render for WarcraftDialogHeaderView {
    type Model = WarcraftDialogHeaderModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let title = self.title.clone();
        let on_close = self.on_close;
        rsx! {
            WarcraftDialogHeader {
                title,
                on_close,
            }
        }
    }
}

impl ddd::Layered for WarcraftDialogHeaderView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for WarcraftDialogHeaderView {}
