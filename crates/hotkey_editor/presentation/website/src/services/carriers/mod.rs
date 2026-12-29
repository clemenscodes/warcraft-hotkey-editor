use crate::components::app::components::shell::components::icons::ResolvedIcon;
use crate::services::editor::model::EditorModel;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InspectedAbility {
    ability_name: String,
    carrier_unit_identities: Vec<ObjectIdentity>,
}

impl From<(String, Vec<ObjectIdentity>)> for InspectedAbility {
    fn from((ability_name, carrier_unit_identities): (String, Vec<ObjectIdentity>)) -> Self {
        Self {
            ability_name,
            carrier_unit_identities,
        }
    }
}

impl InspectedAbility {
    pub(crate) fn ability_name(&self) -> &str {
        &self.ability_name
    }

    pub(crate) fn carrier_unit_identities(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_identities
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CarrierUnitView {
    unit_identity: ObjectIdentity,
    name: String,
    icon_address: Option<String>,
}

impl From<(&EditorModel, ObjectIdentity)> for CarrierUnitView {
    fn from((editor_model, unit_identity): (&EditorModel, ObjectIdentity)) -> Self {
        let icon = ResolvedIcon::from((editor_model, unit_identity));
        let icon_address = icon.icon_address().map(str::to_owned);
        let name = icon.resolve_name(unit_identity);
        Self {
            unit_identity,
            name,
            icon_address,
        }
    }
}

impl CarrierUnitView {
    pub(crate) fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }
}

pub(crate) fn resolve_carriers(
    editor_model: &EditorModel,
    carrier_unit_identities: &[ObjectIdentity],
) -> Vec<CarrierUnitView> {
    let units = carrier_unit_identities.iter();
    units
        .map(|unit| CarrierUnitView::from((editor_model, *unit)))
        .collect()
}
