use super::TemplatesDialogBody;
use super::components::shared::template_card::TemplateCardView;
use browser_application::frame::Region;
use dioxus::prelude::*;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct TemplatesDialogBodyView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for TemplatesDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for TemplatesDialogBodyView {}

impl Region for TemplatesDialogBodyView {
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
