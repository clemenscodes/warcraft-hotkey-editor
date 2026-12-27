use super::components::warcraft_dialog_header::WarcraftDialogHeaderView;
use browser_application::frame::{Frame, Region};
use dioxus::prelude::Element;

#[derive(Clone, PartialEq, Default)]
pub struct WarcraftDialogFrame<Body: Region<Output = Element>, Footer: Region<Output = Element>> {
    pub(super) header: WarcraftDialogHeaderView,
    pub(super) body: Body,
    pub(super) footer: Footer,
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>> Frame
    for WarcraftDialogFrame<Body, Footer>
{
    type Output = Element;
    type Header = WarcraftDialogHeaderView;
    type Body = Body;
    type Footer = Footer;

    fn body(&self) -> Self::Body {
        self.body.clone()
    }

    fn maybe_header(&self) -> Option<Self::Header> {
        let header = self.header.clone();
        Some(header)
    }

    fn maybe_footer(&self) -> Option<Self::Footer> {
        let footer = self.footer.clone();
        Some(footer)
    }
}
