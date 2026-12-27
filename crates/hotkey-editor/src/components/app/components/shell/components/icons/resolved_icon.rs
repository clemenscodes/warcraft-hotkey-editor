use super::IconUrl;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResolvedIcon {
    name: Option<String>,
    icon_url: Option<String>,
}

impl From<(&Catalog, ObjectIdentity)> for ResolvedIcon {
    fn from((catalog, identity): (&Catalog, ObjectIdentity)) -> Self {
        let object = catalog.maybe_object(identity);
        let icon = object.and_then(|object| object.icons().first());
        let icon_url = icon.map(|icon| IconUrl::from_database_path(icon).to_string());
        let name = object.and_then(|object| object.names().first().cloned());
        Self { name, icon_url }
    }
}

impl ResolvedIcon {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn name_or(&self, fallback_id: ObjectIdentity) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => fallback_id.text().to_owned(),
        }
    }

    pub fn icon_url(&self) -> Option<&str> {
        self.icon_url.as_deref()
    }
}
