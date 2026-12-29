use super::InformationDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct InformationDialogBodyView {
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
}

impl Layer for InformationDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for InformationDialogBodyView {}

impl Region for InformationDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let introduction = self.introduction;
        let caution = self.caution;
        rsx! {
            InformationDialogBody {
                introduction,
                caution,
            }
        }
    }
}
