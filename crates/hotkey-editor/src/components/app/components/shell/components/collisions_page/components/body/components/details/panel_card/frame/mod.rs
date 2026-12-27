use browser_application::frame::{Frame, Region};
use dioxus::prelude::Element;
use frame_infrastructure_region_dioxus::EmptyRegion;

#[derive(Clone, PartialEq, Default)]
pub struct PanelCardFrame<Body: Region<Output = Element>> {
    pub(super) body: Body,
}

impl<Body: Region<Output = Element>> Frame for PanelCardFrame<Body> {
    type Output = Element;
    type Header = EmptyRegion;
    type Body = Body;
    type Footer = EmptyRegion;

    fn body(&self) -> Self::Body {
        self.body.clone()
    }
}
