use super::IconAddress;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResolvedIcon {
    name: Option<String>,
    icon_address: Option<String>,
}

impl From<(&Catalog, ObjectIdentity)> for ResolvedIcon {
    fn from((catalog, identity): (&Catalog, ObjectIdentity)) -> Self {
        let object = catalog.maybe_object(identity);
        let icon = object.and_then(|object| object.icons().first());
        let icon_address = icon.map(|icon| IconAddress::parse_database_path(icon).to_string());
        let name = object.and_then(|object| object.names().first().cloned());
        Self { name, icon_address }
    }
}

impl ResolvedIcon {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn resolve_name(&self, fallback_identity: ObjectIdentity) -> String {
        let name = self.name.as_deref();
        name.unwrap_or(fallback_identity.text()).to_owned()
    }

    pub fn icon_address(&self) -> Option<&str> {
        self.icon_address.as_deref()
    }
}
