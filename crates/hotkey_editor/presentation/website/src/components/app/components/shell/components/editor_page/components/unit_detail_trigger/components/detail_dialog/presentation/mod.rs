use super::model::DetailDialogModel;
use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::editor::model::EditorModel;
use crate::services::editor::model::use_editor_model;
use dioxus::prelude::{Callback, ReadableExt, use_memo, use_reactive};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::unit::UnitProfileQuery;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub(super) struct ResolvedDialogUnit {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) unit_name: String,
    pub(super) portrait_address: Option<String>,
    pub(super) description_text: String,
    pub(super) has_hero_attributes: bool,
}

impl From<(&EditorModel, ObjectIdentity)> for ResolvedDialogUnit {
    fn from((editor_model, unit_identity): (&EditorModel, ObjectIdentity)) -> Self {
        let unit_query = UnitProfileQuery { unit_identity };
        let unit_profile = editor_model.game_guide().resolve_query(unit_query);
        let unit_profile = unit_profile.expect("the dialog belongs to a unit of the catalog");
        let icon = unit_profile.icon.as_ref();
        let portrait_address = icon.map(|icon| IconAddress::parse_icon_path(icon).to_string());
        Self {
            unit_identity,
            unit_name: unit_profile.name,
            portrait_address,
            description_text: unit_profile.description,
            has_hero_attributes: unit_profile.has_hero_attributes,
        }
    }
}

pub(super) struct DetailDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) icon: ResolvedDialogUnit,
}

impl Layer for DetailDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DetailDialogPresentation {
    type Model = DetailDialogModel;
}

pub(super) fn use_detail_dialog(props: &DetailDialogModel) -> DetailDialogPresentation {
    let editor_model = use_editor_model();
    let open_state = props.open_state;
    let open_change_handler = props.open_change_handler;
    let unit_identity = props.unit_identity;
    let resolved_memo = use_memo(use_reactive!(|unit_identity| {
        ResolvedDialogUnit::from((&*editor_model.read(), unit_identity))
    }));
    let icon = resolved_memo.read().clone();
    DetailDialogPresentation {
        open_state,
        open_change_handler,
        icon,
    }
}
