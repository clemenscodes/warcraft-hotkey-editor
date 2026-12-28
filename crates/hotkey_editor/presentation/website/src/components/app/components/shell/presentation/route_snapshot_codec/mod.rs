use crate::components::app::route::Route;
use crate::services::navigation::app_view::CollisionKind;
use crate::services::navigation::editor_navigation::DecodedEditorNavigation;
use crate::services::navigation::snapshot::NavigationSnapshot;
use hotkey_editor_application::game_reference::GameReference;

impl From<(&GameReference, &Route)> for NavigationSnapshot {
    fn from((game_reference, route): (&GameReference, &Route)) -> Self {
        match route {
            Route::Editor {
                race,
                mode,
                unit,
                search_query,
            } => {
                let navigation = DecodedEditorNavigation::decode(
                    game_reference,
                    race.as_deref(),
                    mode.as_deref(),
                    unit.as_deref(),
                    search_query.as_deref(),
                );
                Self::Editor(navigation)
            }
            Route::Collisions { kind, entry } => {
                let collision_kind = CollisionKind::parse_query_parameter(kind.as_deref());
                let selected_entry = entry.clone().filter(|value| !value.is_empty());
                Self::Collisions {
                    kind: collision_kind,
                    entry: selected_entry,
                }
            }
            Route::Resolve { entry } => {
                let selected_entry = entry.clone().filter(|value| !value.is_empty());
                Self::Resolve {
                    entry: selected_entry,
                }
            }
        }
    }
}

impl From<&NavigationSnapshot> for Route {
    fn from(snapshot: &NavigationSnapshot) -> Self {
        match snapshot {
            NavigationSnapshot::Editor(navigation) => {
                let race = navigation.race();
                let race_label = race.slug().to_string();
                let race = Some(race_label);
                let mode = Some(navigation.unit_modes().to_string());
                let unit = navigation
                    .selected_unit_identity()
                    .map(|unit_identity| unit_identity.text().to_string());
                let search_query = if navigation.search_query().is_empty() {
                    None
                } else {
                    Some(navigation.search_query().to_owned())
                };
                Self::Editor {
                    race,
                    mode,
                    unit,
                    search_query,
                }
            }
            NavigationSnapshot::Collisions { kind, entry } => {
                let kind_slug = kind.kind_parameter().to_string();
                let selected_entry = entry.clone().filter(|value| !value.is_empty());
                Self::Collisions {
                    kind: Some(kind_slug),
                    entry: selected_entry,
                }
            }
            NavigationSnapshot::Resolve { entry } => {
                let selected_entry = entry.clone().filter(|value| !value.is_empty());
                Self::Resolve {
                    entry: selected_entry,
                }
            }
        }
    }
}
