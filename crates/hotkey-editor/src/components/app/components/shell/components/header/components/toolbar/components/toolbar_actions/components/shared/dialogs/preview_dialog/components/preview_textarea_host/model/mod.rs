use super::view::PreviewTextareaHostView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct PreviewTextareaHostModel;

impl From<&PreviewTextareaHostView> for PreviewTextareaHostModel {
    fn from(_view: &PreviewTextareaHostView) -> Self {
        Self
    }
}

impl Layer for PreviewTextareaHostModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewTextareaHostModel {
    type View = PreviewTextareaHostView;
}

impl ddd::Layered for PreviewTextareaHostModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for PreviewTextareaHostModel {
    type View = PreviewTextareaHostView;
}
