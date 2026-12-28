use super::components::body::BodyView;
use super::components::collisions_breadcrumbs::CollisionsBreadcrumbsView;
use browser_application::frame::Frame;
use dioxus::prelude::Element;
use frame_infrastructure_region_dioxus::EmptyRegion;

#[derive(Clone, PartialEq, Default)]
pub struct CollisionsPageFrame {
    pub(super) header: CollisionsBreadcrumbsView,
    pub(super) body: BodyView,
}

impl Frame for CollisionsPageFrame {
    type Output = Element;
    type Header = CollisionsBreadcrumbsView;
    type Body = BodyView;
    type Footer = EmptyRegion;

    fn body(&self) -> Self::Body {
        self.body.clone()
    }

    fn maybe_header(&self) -> Option<Self::Header> {
        let header = self.header.clone();
        Some(header)
    }
}
