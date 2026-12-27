use super::TemplatesDialogBody;
use super::components::shared::template_card::TemplateCardView;
use super::model::TemplatesDialogBodyModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct TemplatesDialogBodyView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for TemplatesDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for TemplatesDialogBodyView {}

impl Render for TemplatesDialogBodyView {
    type Model = TemplatesDialogBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let cards = self.cards.clone();
        rsx! {
            TemplatesDialogBody {
                cards,
            }
        }
    }
}

impl ddd::Layered for TemplatesDialogBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for TemplatesDialogBodyView {}
