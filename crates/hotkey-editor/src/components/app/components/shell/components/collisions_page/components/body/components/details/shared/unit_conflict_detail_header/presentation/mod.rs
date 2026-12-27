use super::model::UnitConflictDetailHeaderModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;
use warcraft_api::WarcraftObjectId;

pub struct UnitConflictDetailHeaderPresentation {
    pub(super) name: String,
    pub(super) unit_id: WarcraftObjectId,
    pub(super) icon_url: Option<String>,
    pub(super) count: usize,
    pub(super) meta_name: String,
}

impl From<&UnitConflictDetailHeaderModel> for UnitConflictDetailHeaderPresentation {
    fn from(model: &UnitConflictDetailHeaderModel) -> Self {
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

impl Layer for UnitConflictDetailHeaderPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitConflictDetailHeaderPresentation {
    type Model = UnitConflictDetailHeaderModel;
}
