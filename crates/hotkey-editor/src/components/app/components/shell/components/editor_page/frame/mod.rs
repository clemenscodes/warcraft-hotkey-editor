use super::components::editor_workspace::EditorWorkspaceView;
use super::components::tabs_bar::TabsBarView;
use browser_application::frame::Frame;
use dioxus::prelude::Element;
use frame_infrastructure_region_dioxus::EmptyRegion;

#[derive(Clone, PartialEq, Default)]
pub struct EditorPageFrame {
    pub(super) header: TabsBarView,
    pub(super) body: EditorWorkspaceView,
}

impl Frame for EditorPageFrame {
    type Output = Element;
    type Header = TabsBarView;
    type Body = EditorWorkspaceView;
    type Footer = EmptyRegion;

    fn body(&self) -> Self::Body {
        self.body.clone()
    }

    fn maybe_header(&self) -> Option<Self::Header> {
        let header = self.header.clone();
        Some(header)
    }
}
