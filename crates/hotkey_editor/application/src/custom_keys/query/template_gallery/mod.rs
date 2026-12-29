use crate::identity::ObjectIdentity;
use crate::template::TemplatePreview;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TemplateGalleryQuery {
    pub unit_identity: ObjectIdentity,
}

impl Layer for TemplateGalleryQuery {
    type Layer = ApplicationLayer;
}

impl Query for TemplateGalleryQuery {
    type Output = Vec<TemplatePreview>;
}
