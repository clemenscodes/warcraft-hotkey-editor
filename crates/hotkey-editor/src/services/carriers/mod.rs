use crate::components::app::components::shell::components::icons::ResolvedIcon;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InspectedAbility {
    ability_name: String,
    carrier_unit_ids: Vec<ObjectIdentity>,
}

impl From<(String, Vec<ObjectIdentity>)> for InspectedAbility {
    fn from((ability_name, carrier_unit_ids): (String, Vec<ObjectIdentity>)) -> Self {
        Self {
            ability_name,
            carrier_unit_ids,
        }
    }
}

impl InspectedAbility {
    pub(crate) fn ability_name(&self) -> &str {
        &self.ability_name
    }

    pub(crate) fn carrier_unit_ids(&self) -> &[ObjectIdentity] {
        &self.carrier_unit_ids
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CarrierUnitView {
    unit_id: ObjectIdentity,
    name: String,
    icon_url: Option<String>,
}

impl From<(&Catalog, ObjectIdentity)> for CarrierUnitView {
    fn from((catalog, unit_id): (&Catalog, ObjectIdentity)) -> Self {
        let icon = ResolvedIcon::from((catalog, unit_id));
        let icon_url = icon.icon_url().map(str::to_owned);
        let name = icon.name_or(unit_id);
        Self {
            unit_id,
            name,
            icon_url,
        }
    }
}

impl CarrierUnitView {
    pub(crate) fn unit_id(&self) -> ObjectIdentity {
        self.unit_id
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }
}

pub(crate) fn for_unit_ids(
    catalog: &Catalog,
    carrier_unit_ids: &[ObjectIdentity],
) -> Vec<CarrierUnitView> {
    let units = carrier_unit_ids.iter();
    units
        .map(|unit| CarrierUnitView::from((catalog, *unit)))
        .collect()
}
