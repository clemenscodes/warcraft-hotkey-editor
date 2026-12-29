use super::model::HeaderBlockModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub struct HeaderBlockPresentation {
    pub(super) name: String,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) icon_address: Option<String>,
    pub(super) count: usize,
    pub(super) metadata_name: String,
}

impl From<&HeaderBlockModel> for HeaderBlockPresentation {
    fn from(model: &HeaderBlockModel) -> Self {
        let unit = &model.unit;
        let name = unit.name().to_owned();
        let unit_identity = unit.unit_identity();
        let icon_address = unit.icon_address().map(str::to_owned);
        let count = model.count;
        let metadata_name = name.clone();
        Self {
            name,
            unit_identity,
            icon_address,
            count,
            metadata_name,
        }
    }
}

impl Layer for HeaderBlockPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for HeaderBlockPresentation {
    type Model = HeaderBlockModel;
}
