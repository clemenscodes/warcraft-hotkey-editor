use super::view::MetadataLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct MetadataLineModel {
    pub name: String,
    pub unit_id: ObjectIdentity,
    pub count: usize,
}

impl From<&MetadataLineView> for MetadataLineModel {
    fn from(view: &MetadataLineView) -> Self {
        let MetadataLineView {
            name,
            unit_id,
            count,
        } = view.clone();
        Self {
            name,
            unit_id,
            count,
        }
    }
}

impl Layer for MetadataLineModel {
    type Layer = PresentationLayer;
}

impl Model for MetadataLineModel {
    type View = MetadataLineView;
}
