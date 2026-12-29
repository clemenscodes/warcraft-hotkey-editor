use super::IconAddress;
use crate::services::editor::model::EditorModel;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResolvedIcon {
    name: Option<String>,
    icon_address: Option<String>,
}

impl From<(&EditorModel, ObjectIdentity)> for ResolvedIcon {
    fn from((editor_model, identity): (&EditorModel, ObjectIdentity)) -> Self {
        let object = editor_model.maybe_object(identity);
        let icon = object.as_ref().and_then(|object| object.icon.as_ref());
        let icon_address = icon.map(|icon| IconAddress::parse_icon_path(icon).to_string());
        let name = object.and_then(|object| object.name);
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
