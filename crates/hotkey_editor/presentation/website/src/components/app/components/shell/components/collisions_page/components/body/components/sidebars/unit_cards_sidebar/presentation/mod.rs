use crate::services::navigation::app_view::CollisionKind;
use super::model::UnitCardsSidebarModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::{CollisionCardContent, CollisionCardData};
use crate::components::app::components::shell::components::collisions_page::presentation::{HotkeyConflictView, UnitPositionConflictView};
use crate::services::collision_selection::CollisionSelection;
use crate::services::collision_selection::context::use_collision_selection;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, Signal};
use std::marker::PhantomData;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) trait SelectedCollisionUnit {
    const COLLISION_KIND: CollisionKind;

    fn selected_unit(collision_selection: CollisionSelection) -> Signal<Option<String>>;
}

impl SelectedCollisionUnit for HotkeyConflictView {
    const COLLISION_KIND: CollisionKind = CollisionKind::Hotkeys;

    fn selected_unit(collision_selection: CollisionSelection) -> Signal<Option<String>> {
        collision_selection.selected_hotkey_unit()
    }
}

impl SelectedCollisionUnit for UnitPositionConflictView {
    const COLLISION_KIND: CollisionKind = CollisionKind::UnitPositions;

    fn selected_unit(collision_selection: CollisionSelection) -> Signal<Option<String>> {
        collision_selection.selected_unit_position()
    }
}

pub(super) struct UnitCardsSidebarPresentation<Conflict: Clone + PartialEq + 'static> {
    pub(super) cards: Vec<CollisionCardData>,
    conflict: PhantomData<Conflict>,
}

impl<Conflict: Clone + PartialEq + 'static> Layer for UnitCardsSidebarPresentation<Conflict> {
    type Layer = PresentationLayer;
}

impl<Conflict: Clone + PartialEq + 'static> Presentation
    for UnitCardsSidebarPresentation<Conflict>
{
    type Model = UnitCardsSidebarModel<Conflict>;
}

pub(super) fn use_unit_cards_sidebar_presentation<
    Conflict: Clone + PartialEq + SelectedCollisionUnit + 'static,
>(
    props: &UnitCardsSidebarModel<Conflict>,
) -> UnitCardsSidebarPresentation<Conflict> {
    let collision_selection = use_collision_selection();
    let selected_unit = Conflict::selected_unit(collision_selection);
    let view_navigation = use_view_navigation();
    let selected_key = selected_unit.read().clone();
    let cards = props
        .units
        .iter()
        .map(|unit_view| {
            let selection_state = selected_key.as_deref() == Some(unit_view.key());
            let unit = unit_view.unit();
            let icon_address = unit.icon_address().map(str::to_owned);
            let name = unit.name().to_owned();
            let unit_identity = unit.unit_identity();
            let collision_count = unit_view.collision_count();
            let clicked_key = unit_view.key().to_owned();
            let click_handler = EventHandler::new(move |_event: MouseEvent| {
                view_navigation
                    .select_collision_entry(Conflict::COLLISION_KIND, clicked_key.clone())
            });
            let content = CollisionCardContent::Unit {
                icon_address,
                name,
                unit_identity,
            };
            CollisionCardData {
                selection_state,
                click_handler,
                count: collision_count,
                content,
            }
        })
        .collect();
    let conflict = PhantomData;
    UnitCardsSidebarPresentation { cards, conflict }
}
