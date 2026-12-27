use super::InfoDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::*;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct InfoDialogBodyView {
    pub intro: &'static str,
    pub warning: Option<&'static str>,
}

impl Layer for InfoDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for InfoDialogBodyView {}

impl Region for InfoDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let intro = self.intro;
        let warning = self.warning;
        rsx! {
            InfoDialogBody {
                intro,
                warning,
            }
        }
    }
}
