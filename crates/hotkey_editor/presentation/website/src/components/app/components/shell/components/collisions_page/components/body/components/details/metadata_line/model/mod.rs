use super::view::MetadataLineView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct MetadataLineModel {
    pub name: String,
    pub unit_identity: ObjectIdentity,
    pub count: usize,
}

impl From<&MetadataLineView> for MetadataLineModel {
    fn from(view: &MetadataLineView) -> Self {
        let MetadataLineView {
            name,
            unit_identity,
            count,
        } = view.clone();
        Self {
            name,
            unit_identity,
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
