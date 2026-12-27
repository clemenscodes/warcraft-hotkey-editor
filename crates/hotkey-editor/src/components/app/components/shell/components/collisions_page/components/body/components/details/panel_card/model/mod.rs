use super::view::PanelCardView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PanelCardModel<Body: Region<Output = Element>> {
    pub body: Body,
}

impl<Body: Region<Output = Element>> From<&PanelCardView<Body>> for PanelCardModel<Body> {
    fn from(view: &PanelCardView<Body>) -> Self {
        let PanelCardView { body } = view.clone();
        Self { body }
    }
}

impl<Body: Region<Output = Element>> Layer for PanelCardModel<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>> Model for PanelCardModel<Body> {
    type View = PanelCardView<Body>;
}
