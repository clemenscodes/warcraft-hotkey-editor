use super::presentation::FollowerPresentation;
use super::view::DragFollowerGhostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DragFollowerGhostModel {
    pub presentation: Option<FollowerPresentation>,
}

impl From<&DragFollowerGhostView> for DragFollowerGhostModel {
    fn from(view: &DragFollowerGhostView) -> Self {
        let DragFollowerGhostView { presentation } = view.clone();
        Self { presentation }
    }
}

impl Layer for DragFollowerGhostModel {
    type Layer = PresentationLayer;
}

impl Model for DragFollowerGhostModel {
    type View = DragFollowerGhostView;
}
