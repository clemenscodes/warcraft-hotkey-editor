use super::model::DetailDialogModel;
use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::game_reference::use_game_reference;
use dioxus::prelude::{Callback, ReadableExt, use_memo, use_reactive};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use warcraft_application::unit::UnitView;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Clone, PartialEq)]
pub(super) struct ResolvedDialogUnit {
    pub(super) unit_name: String,
    pub(super) portrait_address: Option<String>,
    pub(super) description_text: String,
    pub(super) combat: UnitCombat,
    pub(super) hero_attributes: Option<HeroAttributes>,
    pub(super) evasion: Evasion,
}

impl From<(&Catalog, ObjectIdentity)> for ResolvedDialogUnit {
    fn from((catalog, unit_identity): (&Catalog, ObjectIdentity)) -> Self {
        let unit_object = catalog.maybe_object(unit_identity);
        let definition = unit_object.and_then(|object| object.definition().maybe_unit());
        let (unit_object, definition) = unit_object
            .zip(definition)
            .expect("the dialog belongs to a unit of the catalog");
        let unit_view = UnitView::from((unit_object, definition));
        let unit_name = unit_view.maybe_name().unwrap_or("(unnamed)").to_owned();
        let portrait_address = unit_view
            .maybe_icon()
            .map(|icon| IconAddress::parse_database_path(icon).to_string());
        let description_text = unit_view.maybe_ubertip().unwrap_or_default().to_owned();
        let combat = definition.combat();
        let hero_attributes = definition.maybe_hero_attributes();
        let evasion_chance = catalog.resolve_evasion_chance(unit_identity);
        let evasion = Evasion::from(f32::from(evasion_chance));
        Self {
            unit_name,
            portrait_address,
            description_text,
            combat,
            hero_attributes,
            evasion,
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
    let game_reference = use_game_reference();
    let open_state = props.open_state;
    let open_change_handler = props.open_change_handler;
    let unit_identity = props.unit_identity;
    let resolved_memo = use_memo(use_reactive!(|unit_identity| {
        ResolvedDialogUnit::from((game_reference.read().catalog(), unit_identity))
    }));
    let icon = resolved_memo.read().clone();
    DetailDialogPresentation {
        open_state,
        open_change_handler,
        icon,
    }
}
