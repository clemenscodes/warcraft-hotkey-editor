use super::model::DetailDialogModel;
use crate::components::app::components::shell::components::icons::IconUrl;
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
    pub(super) portrait_url: Option<String>,
    pub(super) description_text: String,
    pub(super) combat: UnitCombat,
    pub(super) hero_attributes: Option<HeroAttributes>,
    pub(super) evasion: Evasion,
}

impl TryFrom<(&Catalog, ObjectIdentity)> for ResolvedDialogUnit {
    type Error = &'static str;

    fn try_from((catalog, unit_id): (&Catalog, ObjectIdentity)) -> Result<Self, Self::Error> {
        let unit_object = catalog
            .maybe_object(unit_id)
            .ok_or("Unit not found in database.")?;
        let definition = unit_object
            .definition()
            .maybe_unit()
            .ok_or("Selected object is not a unit.")?;
        let unit_view = UnitView::from((unit_object, definition));
        let unit_name = unit_view.maybe_name().unwrap_or("(unnamed)").to_owned();
        let portrait_url = unit_view
            .maybe_icon()
            .map(|icon| IconUrl::from_database_path(icon).to_string());
        let description_text = unit_view.maybe_ubertip().unwrap_or_default().to_owned();
        let combat = definition.combat();
        let hero_attributes = definition.maybe_hero_attributes();
        let evasion_chance = catalog.resolve_evasion_chance(unit_id);
        let evasion = Evasion::from(f32::from(evasion_chance));
        Ok(Self {
            unit_name,
            portrait_url,
            description_text,
            combat,
            hero_attributes,
            evasion,
        })
    }
}

pub(super) struct DetailDialogPresentation {
    pub(super) open: bool,
    pub(super) on_open_change: Callback<bool>,
    pub(super) icon: Option<ResolvedDialogUnit>,
}

impl Layer for DetailDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DetailDialogPresentation {
    type Model = DetailDialogModel;
}

pub(super) fn use_detail_dialog(props: &DetailDialogModel) -> DetailDialogPresentation {
    let game_reference = use_game_reference();
    let open = props.open;
    let on_open_change = props.on_open_change;
    let unit_id = props.unit_id;
    let resolved_memo = use_memo(use_reactive!(|unit_id| {
        ResolvedDialogUnit::try_from((game_reference.read().catalog(), unit_id)).ok()
    }));
    let icon = resolved_memo.read().clone();
    DetailDialogPresentation {
        open,
        on_open_change,
        icon,
    }
}
