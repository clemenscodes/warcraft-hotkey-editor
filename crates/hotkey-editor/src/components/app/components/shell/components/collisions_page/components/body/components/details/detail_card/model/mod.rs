use super::view::DetailCardView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DetailCardModel<Body: Region<Output = Element>> {
    pub body: Body,
}

impl<Body: Region<Output = Element>> From<&DetailCardView<Body>> for DetailCardModel<Body> {
    fn from(view: &DetailCardView<Body>) -> Self {
        let DetailCardView { body } = view.clone();
        Self { body }
    }
}

impl<Body: Region<Output = Element>> Layer for DetailCardModel<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>> Model for DetailCardModel<Body> {
    type View = DetailCardView<Body>;
}
