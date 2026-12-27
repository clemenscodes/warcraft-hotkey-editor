use super::InfoDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct InfoDialogBodyView {
    pub intro: &'static str,
    pub caution: Option<&'static str>,
}

impl Layer for InfoDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for InfoDialogBodyView {}

impl Region for InfoDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let intro = self.intro;
        let caution = self.caution;
        rsx! {
            InfoDialogBody {
                intro,
                caution,
            }
        }
    }
}
