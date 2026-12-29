use super::TemplatesDialogBody;
use super::components::template_card::TemplateCardView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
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
