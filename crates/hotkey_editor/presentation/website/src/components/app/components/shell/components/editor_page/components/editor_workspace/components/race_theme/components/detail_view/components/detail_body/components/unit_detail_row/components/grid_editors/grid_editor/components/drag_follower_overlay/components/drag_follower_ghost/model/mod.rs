use super::presentation::FollowerPresentation;
use super::view::DragFollowerGhostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
