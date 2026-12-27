use super::model::HeaderBlockModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_core_identity::ObjectIdentity;

pub struct HeaderBlockPresentation {
    pub(super) name: String,
    pub(super) unit_id: ObjectIdentity,
    pub(super) icon_url: Option<String>,
    pub(super) count: usize,
    pub(super) meta_name: String,
}

impl From<&HeaderBlockModel> for HeaderBlockPresentation {
    fn from(model: &HeaderBlockModel) -> Self {
        let unit = &model.unit;
        let name = unit.name().to_owned();
        let unit_id = unit.unit_id();
        let icon_url = unit.icon_url().map(str::to_owned);
        let count = model.count;
        let meta_name = name.clone();
        Self {
            name,
            unit_id,
            icon_url,
            count,
            meta_name,
        }
    }
}

impl Layer for HeaderBlockPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for HeaderBlockPresentation {
    type Model = HeaderBlockModel;
}
